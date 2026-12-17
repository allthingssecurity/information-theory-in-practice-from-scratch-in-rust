//! A noisy wire (chapter 16): binary digits sent down a line that flips
//! each one with the same small chance, and the codes that add digits back
//! on purpose so that the far end can see, or mend, what the line broke.
//!
//!   taar wire --capacity              the most a digit sent can carry,
//!                                     1 − H(p), for a few chances p
//!   taar wire --at K IN OUT           IN with binary digit K flipped
//!   taar wire --compare A B           where two files differ
//!   taar wire [--flip P] [--seed S] [--code C] IN OUT
//!        IN sent down a wire that flips each digit with chance P (0.01),
//!        with code C (none, repeat3, repeat5, parity, hamming); what
//!        arrived is written to OUT
//!   taar wire --codes [--flip P] [--digits N] [--seed S]
//!        every code against the same wire, N data digits each
//!   taar wire --telegram --from TEXT [--at K | --flip P --trials N] MSG
//!        MSG plain and coded by chapter 6's model (both ends read TEXT
//!        first, in capitals), with one digit K flipped, or sent N times
//!        with and without Hamming(7,4)
//!   taar wire --signs ...             slopes sent as signs (`signs`)
//!
//! The flips come from a seed (chapter 9's splitmix64), so every count here
//! is the same on every machine.

use crate::huffman::Digits;
use crate::kl::{name, read};
use crate::model::{self, Adaptive};
use crate::net::{SEED, Seeded};
use crate::signs::{self, Send};

/// A wire that flips each binary digit with chance `p`, the flips drawn
/// from a seed.
pub struct Wire {
    below: u64,
    draws: Seeded,
    pub flips: u64,
}

impl Wire {
    pub fn new(p: f64, seed: u64) -> Wire {
        // a digit flips when a draw between 0 and 2^64 lands below p × 2^64
        let below = (p.clamp(0.0, 1.0) * 2f64.powi(64)) as u64;
        Wire {
            below,
            draws: Seeded::new(seed),
            flips: 0,
        }
    }

    /// What arrives at the far end when `sent` goes down the wire.
    pub fn send(&mut self, sent: &[u8]) -> Vec<u8> {
        let mut got = sent.to_vec();
        for d in got.iter_mut() {
            if self.draws.draw() < self.below {
                *d ^= 1; // 0 becomes 1, 1 becomes 0
                self.flips += 1;
            }
        }
        got
    }
}

/// The binary digits of some bytes, each byte's highest digit first.
pub fn digits(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 * bytes.len());
    for b in bytes {
        out.extend((0..8).rev().map(|i| b >> i & 1));
    }
    out
}

/// Bytes from binary digits, eight at a time (a short last byte is padded
/// with 0s).
pub fn bytes(digits: &[u8]) -> Vec<u8> {
    let byte = |c: &[u8]| -> u8 {
        c.iter().enumerate().map(|(i, &d)| d << (7 - i)).sum()
    };
    digits.chunks(8).map(byte).collect()
}

/// The chapter's codes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Code {
    /// Each digit sent once.
    Plain,
    /// Each digit sent n times; the far end takes the majority.
    Repeat(usize),
    /// k digits, then one check digit that makes the count of 1s even.
    Parity(usize),
    /// 4 digits in 7 with three checks: mends any one flip in the 7.
    Hamming,
}

impl Code {
    pub fn name(self) -> String {
        match self {
            Code::Plain => "none".to_string(),
            Code::Repeat(n) => format!("repeat {n} times"),
            Code::Parity(k) => format!("a check digit after {k}"),
            Code::Hamming => "Hamming(7,4)".to_string(),
        }
    }

    /// One block: (data digits, digits sent).
    pub fn block(self) -> (usize, usize) {
        match self {
            Code::Plain => (1, 1),
            Code::Repeat(n) => (1, n),
            Code::Parity(k) => (k, k + 1),
            Code::Hamming => (4, 7),
        }
    }

    /// The code rate: data digits a digit sent.
    pub fn rate(self) -> f64 {
        let (k, n) = self.block();
        k as f64 / n as f64
    }

    /// The digits to send for `data`; a short last block is padded with 0s.
    pub fn encode(self, data: &[u8]) -> Vec<u8> {
        let (k, n) = self.block();
        let mut out = Vec::with_capacity(data.len().div_ceil(k) * n);
        for c in data.chunks(k) {
            let mut d = c.to_vec();
            d.resize(k, 0);
            match self {
                Code::Plain => out.extend(d),
                Code::Repeat(n) => out.extend(vec![d[0]; n]),
                Code::Parity(_) => {
                    let check = d.iter().sum::<u8>() % 2;
                    out.extend(d);
                    out.push(check);
                }
                Code::Hamming => out.extend(hamming(&d)),
            }
        }
        out
    }

    /// The `n` data digits back from what arrived, and how many blocks the
    /// far end saw were hit (copies that disagree, a check that failed).
    pub fn decode(self, got: &[u8], n: usize) -> (Vec<u8>, u64) {
        let (_, len) = self.block();
        let mut out = Vec::with_capacity(n + 7);
        let mut seen = 0;
        for c in got.chunks(len) {
            let ones = c.iter().filter(|&&d| d == 1).count();
            match self {
                Code::Plain => out.extend(c),
                Code::Repeat(r) => {
                    seen += (ones != 0 && ones != r) as u64;
                    out.push((2 * ones > r) as u8); // the majority
                }
                Code::Parity(k) => {
                    seen += (ones % 2 == 1) as u64;
                    out.extend(&c[..k]); // seen, but not mended
                }
                Code::Hamming => {
                    let (d, place) = unhamming(c);
                    seen += (place != 0) as u64;
                    out.extend(d);
                }
            }
        }
        out.truncate(n);
        (out, seen)
    }
}

/// Hamming(7,4) as Shannon's 1948 paper lays it out (section 17): places 1
/// to 7, the four data digits in places 3, 5, 6 and 7, the three checks in
/// places 1, 2 and 4. Each check makes the count of 1s in its group even.
pub fn hamming(d: &[u8]) -> [u8; 7] {
    let (x3, x5, x6, x7) = (d[0], d[1], d[2], d[3]);
    let x4 = (x5 + x6 + x7) % 2; // group 4, 5, 6, 7
    let x2 = (x3 + x6 + x7) % 2; // group 2, 3, 6, 7
    let x1 = (x3 + x5 + x7) % 2; // group 1, 3, 5, 7
    [x1, x2, x3, x4, x5, x6, x7]
}

/// The far end counts each group again. An odd count is written 1, an even
/// one 0, and the three, read as a binary number, name the place that
/// flipped (0: none). The digit there is turned back.
pub fn unhamming(c: &[u8]) -> ([u8; 4], usize) {
    let x = |i: usize| c[i - 1];
    let a = (x(4) + x(5) + x(6) + x(7)) % 2;
    let b = (x(2) + x(3) + x(6) + x(7)) % 2;
    let g = (x(1) + x(3) + x(5) + x(7)) % 2;
    let place = (4 * a + 2 * b + g) as usize;
    let mut m = [c[0], c[1], c[2], c[3], c[4], c[5], c[6]];
    if place != 0 {
        m[place - 1] ^= 1;
    }
    ([m[2], m[4], m[5], m[6]], place)
}

/// H(p): chapter 2's average surprise of a choice between two, with
/// chances p and 1 − p, in bits.
pub fn h2(p: f64) -> f64 {
    let part = |q: f64| if q > 0.0 { q * (1.0 / q).log2() } else { 0.0 };
    part(p) + part(1.0 - p)
}

/// The capacity of a wire that flips each digit with chance p: what a
/// received digit tells about the digit sent, 1 − H(p) bits a digit sent.
pub fn capacity(p: f64) -> f64 {
    1.0 - h2(p)
}

fn capacity_table() {
    println!("a wire that flips each binary digit with chance p");
    println!("       p    H(p), bits   capacity 1 − H(p), bits a digit sent");
    for p in [0.0, 0.001, 0.01, 0.05, 0.1, 0.11, 0.2, 0.3, 0.4, 0.5] {
        println!("{p:>8}   {:>10.4}   {:>10.4}", h2(p), capacity(p));
    }
}

fn codes(p: f64, n: usize, seed: u64) {
    let mut r = Seeded::new(seed ^ 0x6461_7461); // "data"
    let data: Vec<u8> = (0..n).map(|_| (r.draw() >> 63) as u8).collect();
    println!(
        "{n} data digits, random; each code sent down a wire that flips a \
         digit with chance {p} (seed {seed})"
    );
    println!(
        "the capacity: 1 − H({p}) = {:.4} bits a digit sent",
        capacity(p)
    );
    println!(
        "code                    rate   digits sent    flips   blocks seen  \
         data digits wrong  share wrong"
    );
    for code in [
        Code::Plain,
        Code::Parity(7),
        Code::Hamming,
        Code::Repeat(3),
        Code::Repeat(5),
    ] {
        let sent = code.encode(&data);
        let mut w = Wire::new(p, seed);
        let (back, seen) = code.decode(&w.send(&sent), n);
        let wrong = back.iter().zip(&data).filter(|(a, b)| a != b).count();
        println!(
            "{:<22} {:.3}  {:>12} {:>8}  {:>12}  {:>17}  {:.6}",
            code.name(),
            code.rate(),
            sent.len(),
            w.flips,
            seen,
            wrong,
            wrong as f64 / n as f64
        );
    }
}

fn send(
    code: Code,
    p: f64,
    seed: u64,
    inp: &str,
    out: &str,
) -> Result<(), String> {
    let file = read(inp)?;
    let data = digits(&file);
    let sent = code.encode(&data);
    let mut w = Wire::new(p, seed);
    let (back, seen) = code.decode(&w.send(&sent), data.len());
    let wrong = back.iter().zip(&data).filter(|(a, b)| a != b).count();
    let arrived = bytes(&back);
    let bad = arrived.iter().zip(&file).filter(|(a, b)| a != b).count();
    std::fs::write(out, &arrived).map_err(|e| format!("{out}: {e}"))?;
    println!(
        "sent: {inp}, {} bytes, {} binary digits; code: {}, {} digits on \
         the wire",
        file.len(),
        data.len(),
        code.name(),
        sent.len()
    );
    println!(
        "the wire: each digit flipped with chance {p} (seed {seed}): {} \
         flipped",
        w.flips
    );
    println!(
        "the far end: {seen} blocks seen hit; {wrong} data digits still \
         wrong, in {bad} bytes"
    );
    println!("wrote: {out}, {} bytes", arrived.len());
    Ok(())
}

fn flip_at(k: u64, inp: &str, out: &str) -> Result<(), String> {
    let mut f = read(inp)?;
    let n = 8 * f.len() as u64;
    if k == 0 || k > n {
        return Err(format!("--at {k}: {inp} has {n} binary digits"));
    }
    let i = ((k - 1) / 8) as usize;
    let before = f[i];
    f[i] ^= 0x80 >> ((k - 1) % 8);
    std::fs::write(out, &f).map_err(|e| format!("{out}: {e}"))?;
    println!(
        "flipped: binary digit {k} of {n}, in byte {}: {before:08b} became \
         {:08b}",
        i + 1,
        f[i]
    );
    println!("wrote: {out}, {} bytes", f.len());
    Ok(())
}

fn compare(a: &str, b: &str) -> Result<(), String> {
    let (x, y) = (read(a)?, read(b)?);
    let n = x.len().min(y.len());
    let differ: Vec<usize> = (0..n).filter(|&i| x[i] != y[i]).collect();
    let Some(&first) = differ.first() else {
        println!("the same {} bytes", x.len());
        return Ok(());
    };
    println!(
        "bytes that differ: {} of {}; the first is byte {}",
        differ.len(),
        x.len(),
        first + 1
    );
    println!(
        "from the first to the end: {} bytes, {} of them differ",
        n - first,
        differ.len()
    );
    let s = first.saturating_sub(30);
    for (f, t) in [(a, &x), (b, &y)] {
        println!(
            "{:<12} {}",
            name(f),
            shown(&t[s..(first + 30).min(t.len())])
        );
    }
    Ok(())
}

/// Bytes as one printable line: a line end as |, anything else unprintable
/// as a dot.
fn shown(b: &[u8]) -> String {
    let c = |&c: &u8| match c {
        b'\n' => '|',
        32..=126 => c as char,
        _ => '.',
    };
    b.iter().map(c).collect()
}

/// What `taar wire --telegram` was asked for.
struct Telegram<'a> {
    from: &'a str,
    p: f64,
    trials: u64,
    at: Option<u64>,
    seed: u64,
}

fn telegram(ask: &Telegram, path: &str) -> Result<(), String> {
    let mut novel = read(ask.from)?;
    let mut msg = read(path)?;
    // an editor ends a file with a newline: it is not part of the message
    while msg.last().is_some_and(|b| *b == b'\n' || *b == b'\r') {
        msg.pop();
    }
    novel.make_ascii_uppercase();
    msg.make_ascii_uppercase();
    let mut first = Adaptive::new(4);
    first.read(&novel);
    let c = model::encode(&mut first.clone(), &msg);
    let coded: Vec<u8> = (0..c.count).map(|i| c.get(i) as u8).collect();
    let plain = digits(&msg);
    println!(
        "the telegram: {} bytes, {} binary digits plain; {} coded by \
         chapter 6's model, both ends having read {} in capitals",
        msg.len(),
        plain.len(),
        coded.len(),
        name(ask.from)
    );
    // the far end decodes with its own copy of the model, as it stood
    // after the novel
    let read_back = |got: &[u8]| -> Vec<u8> {
        let d = Digits {
            bytes: bytes(got),
            count: got.len() as u64,
        };
        model::decode(&mut first.clone(), &d, msg.len() as u64)
    };
    if let Some(k) = ask.at {
        for (way, sent) in [("plain", &plain), ("coded", &coded)] {
            if k == 0 || k as usize > sent.len() {
                return Err(format!(
                    "--at {k}: the {way} telegram has {} \
                                    binary digits",
                    sent.len()
                ));
            }
            let mut got = sent.clone();
            got[k as usize - 1] ^= 1;
            let back = match way {
                "plain" => bytes(&got),
                _ => read_back(&got),
            };
            println!("{way}, binary digit {k} of {} flipped:", sent.len());
            println!("  sent:    {}", shown(&msg));
            println!("  arrived: {}", shown(&back));
        }
        return Ok(());
    }
    println!(
        "the wire flips each digit with chance {} (seed {}); each way sent \
         {} times",
        ask.p, ask.seed, ask.trials
    );
    println!(
        "way                        digits sent  arrived exact  wrong bytes"
    );
    let ways = [
        ("plain", false, Code::Plain),
        ("plain, Hamming(7,4)", false, Code::Hamming),
        ("coded", true, Code::Plain),
        ("coded, Hamming(7,4)", true, Code::Hamming),
        ("coded, repeat 3 times", true, Code::Repeat(3)),
    ];
    for (way, is_coded, code) in ways {
        let data = if is_coded { &coded } else { &plain };
        let sent = code.encode(data);
        let mut w = Wire::new(ask.p, ask.seed);
        let (mut exact, mut wrong, mut first_wrong) = (0u64, 0usize, None);
        for _ in 0..ask.trials {
            let (back, _) = code.decode(&w.send(&sent), data.len());
            let text = match (is_coded, &back == data) {
                (true, true) => msg.clone(), // the same digits, the same text
                (true, false) => read_back(&back),
                (false, _) => bytes(&back),
            };
            let bad = text.iter().zip(&msg).filter(|(a, b)| a != b).count();
            exact += (bad == 0) as u64;
            wrong += bad;
            if bad > 0 && first_wrong.is_none() {
                first_wrong = Some(text);
            }
        }
        println!(
            "{way:<26} {:>12}  {:>13}  {:>11.2}",
            sent.len(),
            format!("{exact} of {}", ask.trials),
            wrong as f64 / ask.trials as f64
        );
        if let Some(t) = first_wrong {
            println!("    the first that arrived wrong: {}", shown(&t));
        }
    }
    Ok(())
}

pub fn main(args: &[String]) -> Result<(), String> {
    let mut a: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut flag = |f: &str| -> Option<String> {
        let i = a.iter().position(|x| *x == f)?;
        let v = a.get(i + 1).map_or(String::new(), |v| v.to_string());
        a.drain(i..(i + 2).min(a.len()));
        Some(v)
    };
    let num = |v: Option<String>, f: &str, d: f64| -> Result<f64, String> {
        match v {
            None => Ok(d),
            Some(s) => match s.parse::<f64>() {
                Ok(x) if x >= 0.0 && x.is_finite() => Ok(x),
                _ => Err(format!("{f}: not a number: {s:?}")),
            },
        }
    };
    let p = num(flag("--flip"), "--flip", 0.01)?;
    if p > 1.0 {
        return Err(format!("--flip {p}: a chance is between 0 and 1"));
    }
    let seed = num(flag("--seed"), "--seed", SEED as f64)? as u64;
    let n = num(flag("--digits"), "--digits", 1_000_000.0)? as usize;
    let trials = num(flag("--trials"), "--trials", 10_000.0)? as u64;
    let hidden = num(flag("--hidden"), "--hidden", 256.0)? as usize;
    let steps = num(flag("--steps"), "--steps", 60_000.0)? as usize;
    let block = num(flag("--block"), "--block", 256.0)? as usize;
    let at = match flag("--at") {
        None => None,
        Some(k) => Some(num(Some(k), "--at", 0.0)? as u64),
    };
    let from = flag("--from");
    let code = flag("--code");
    let mut has = |f: &str| match a.iter().position(|x| *x == f) {
        Some(i) => {
            a.remove(i);
            true
        }
        None => false,
    };
    let modes = [
        "--capacity",
        "--codes",
        "--compare",
        "--telegram",
        "--signs",
    ];
    let mode = modes.into_iter().find(|m| has(m));
    let (forget, full) = (has("--forget"), has("--full"));
    let usage = "usage: taar wire --capacity | --codes | --at K IN OUT | \
                 --compare A B | [--flip P] [--code C] IN OUT | --telegram \
                 --from TEXT [--at K] MSG | --signs [--forget | --full] TEXT";
    if hidden == 0 || hidden > 4096 || block == 0 || steps == 0 {
        return Err("--hidden, --block and --steps must be above 0".into());
    }
    match (mode, &a[..]) {
        (Some("--capacity"), []) => {
            capacity_table();
            Ok(())
        }
        (Some("--codes"), []) => {
            codes(p, n.max(1), seed);
            Ok(())
        }
        (Some("--compare"), [x, y]) => compare(x, y),
        (Some("--telegram"), [m]) => {
            let from = from.ok_or("--telegram needs --from TEXT")?;
            let ask = Telegram {
                from: &from,
                p,
                trials: trials.max(1),
                at,
                seed,
            };
            telegram(&ask, m)
        }
        (Some("--signs"), [t]) => {
            let send = match full {
                true => Send::Full,
                false => Send::Signs {
                    memory: !forget,
                    block,
                },
            };
            signs::run(
                &signs::Ask {
                    send,
                    hidden,
                    steps,
                },
                t,
            )
        }
        (None, [i, o]) => match at {
            Some(k) => flip_at(k, i, o),
            None => {
                let code = match code.as_deref() {
                    None | Some("none") => Code::Plain,
                    Some("repeat3") => Code::Repeat(3),
                    Some("repeat5") => Code::Repeat(5),
                    Some("parity") => Code::Parity(7),
                    Some("hamming") => Code::Hamming,
                    Some(c) => {
                        return Err(format!(
                            "--code {c}: none, repeat3, repeat5, parity or \
                             hamming"
                        ));
                    }
                };
                send(code, p, seed, i, o)
            }
        },
        _ => Err(usage.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hamming_by_hand() {
        // section 16.6: the data 1011 in places 3, 5, 6 and 7
        let c = hamming(&[1, 0, 1, 1]);
        assert_eq!(c, [0, 1, 1, 0, 0, 1, 1]);
        // place 6 flips: the checks read 1, 1, 0, which is 6
        let mut got = c;
        got[5] ^= 1;
        assert_eq!(unhamming(&got), ([1, 0, 1, 1], 6));
        assert_eq!(unhamming(&c), ([1, 0, 1, 1], 0));
    }

    #[test]
    fn hamming_mends_any_one_flip_in_every_block() {
        for v in 0..16u8 {
            let d = [v >> 3 & 1, v >> 2 & 1, v >> 1 & 1, v & 1];
            let c = hamming(&d);
            for i in 0..7 {
                let mut got = c;
                got[i] ^= 1;
                assert_eq!(unhamming(&got), (d, i + 1));
            }
        }
    }

    #[test]
    fn every_code_reads_back_from_a_quiet_wire() {
        let data = digits(b"MANY HAPPY RETURNS OF THE DAY STOP 15 TODAY");
        for code in [
            Code::Plain,
            Code::Repeat(3),
            Code::Repeat(5),
            Code::Parity(7),
            Code::Hamming,
        ] {
            let sent = code.encode(&data);
            let got = Wire::new(0.0, SEED).send(&sent);
            assert_eq!(code.decode(&got, data.len()), (data.clone(), 0));
        }
    }

    #[test]
    fn repeat_three_mends_one_flip_of_three() {
        let (d, seen) = Code::Repeat(3).decode(&[1, 0, 1, 0, 0, 1], 2);
        assert_eq!((d, seen), (vec![1, 0], 2));
    }

    #[test]
    fn a_check_digit_sees_one_flip_and_misses_two() {
        let sent = Code::Parity(7).encode(&[1, 0, 1, 1, 0, 0, 1]);
        assert_eq!(sent, [1, 0, 1, 1, 0, 0, 1, 0]);
        let mut one = sent.clone();
        one[2] ^= 1;
        assert_eq!(Code::Parity(7).decode(&one, 7).1, 1);
        let mut two = one.clone();
        two[5] ^= 1;
        assert_eq!(Code::Parity(7).decode(&two, 7).1, 0);
    }

    #[test]
    fn capacity_by_hand() {
        // section 16.3: Shannon's 919 bits a second at 1 flip in 100
        assert_eq!(format!("{:.4}", capacity(0.01)), "0.9192");
        assert_eq!(format!("{:.4}", capacity(0.1)), "0.5310");
        assert_eq!(capacity(0.5), 0.0);
        assert_eq!(capacity(0.0), 1.0);
    }

    #[test]
    fn the_wire_flips_about_p_of_the_digits() {
        let mut w = Wire::new(0.01, SEED);
        w.send(&vec![0; 100_000]);
        assert!((900..1100).contains(&w.flips), "{}", w.flips);
    }

    #[test]
    fn digits_and_bytes_round_trip() {
        let b = b"15 TODAY".to_vec();
        assert_eq!(bytes(&digits(&b)), b);
        assert_eq!(&digits(b"5")[..], &[0, 0, 1, 1, 0, 1, 0, 1]);
    }
}
