//! A model and a coder (chapter 6): chapter 3's guessing game, played while
//! the text goes by. The model starts with no counts at all. It gives the
//! next byte its chances from the counts so far, chapter 5's coder writes
//! the byte with them, and only then does the model count the byte. The
//! decoder does the same with each byte it reads back, so the two ends hold
//! the same counts at every step and no table is ever written down.
//!
//!   taar ctx --encode [--order K] FILE OUT    FILE coded, learning as it goes
//!   taar ctx --decode IN OUT                  and read back
//!   taar ctx --orders K FILE                  orders 0 to K side by side
//!   taar ctx [--order K] [--capitals] [--from TEXT] MESSAGE
//!                        MESSAGE coded letter by letter, after TEXT was read
//!   taar ctx --fixed K FILE                   counts fixed in advance, and
//!                                             the table they need

use std::collections::HashMap;
use std::path::Path;

use crate::arith::{Counted, Decoder, Encoder, Model};
use crate::context::{self, MAX_ORDER};
use crate::huffman::Digits;
use crate::surprise::surprise;

/// The order taar uses when none is given: four bytes known.
pub const ORDER: usize = 4;

/// Each symbol keeps 1 mark of the line, so none is ever impossible; the
/// chances share out the other 65,280, so the line has at most 2^16 marks.
const SHARED: f64 = ((1u64 << 16) - 256) as f64;

/// One row of the two-way table, filled in as the text goes by: each byte
/// seen after one context with its count, and the count of them all.
#[derive(Default, Clone)]
pub struct Row {
    pub seen: Vec<(u8, u32)>,
    pub total: u32,
}

/// One rung of the ladder. `p` holds the chances the shorter context gave.
/// The row keeps `total` parts of the line for what it has seen, by its
/// counts, and one part more for each different byte it has seen (each was
/// new here once): that is its escape, and it is shared out as `p` was.
pub fn blend(p: &mut [f64], row: &Row) {
    let n = row.total as f64;
    let u = row.seen.len() as f64;
    for x in p.iter_mut() {
        *x *= u / (n + u);
    }
    for &(b, c) in &row.seen {
        p[b as usize] += c as f64 / (n + u);
    }
}

/// The adaptive model: a row for every context of 0 to k symbols met so
/// far, and nothing else.
#[derive(Clone)]
pub struct Adaptive {
    k: usize,
    symbols: usize,
    rows: Vec<HashMap<u128, Row>>,
}

/// The last `o` symbols of `before`, as one number (chapter 3's key).
fn key(before: &[u8], o: usize) -> u128 {
    before[before.len() - o..]
        .iter()
        .fold(0, |k, &b| (k << 8) | b as u128)
}

/// What the model says about one symbol: the longest context it has a row
/// for, how often that row has seen the symbol and how often anything, and
/// the symbol's whole-number count out of the total the coder gets.
pub struct Said {
    pub known: usize,
    pub seen: u32,
    pub of: u32,
    pub count: u64,
    pub total: u64,
}

impl Adaptive {
    /// A model of bytes with no counts, for contexts of up to `k` bytes.
    pub fn new(k: usize) -> Adaptive {
        Adaptive::of(k, 256)
    }

    /// A model of `symbols` symbols (0 to symbols - 1), for the small
    /// examples worked by hand.
    pub fn of(k: usize, symbols: usize) -> Adaptive {
        let k = k.min(MAX_ORDER);
        Adaptive {
            k,
            symbols: symbols.clamp(1, 256),
            rows: (0..=k).map(|_| HashMap::new()).collect(),
        }
    }

    /// The chance of every symbol coming next after `before`. Start with
    /// all symbols alike, then let each row, the shortest context first,
    /// keep its share for what it has seen and pass on its escape.
    pub fn chances(&self, before: &[u8]) -> Vec<f64> {
        let mut p = vec![1.0 / self.symbols as f64; self.symbols];
        let known = self.k.min(before.len());
        for (o, rows) in self.rows[..=known].iter().enumerate() {
            match rows.get(&key(before, o)) {
                Some(row) => blend(&mut p, row),
                None => break, // no longer context was seen either
            }
        }
        p
    }

    /// The chances as whole-number counts for chapter 5's coder: 1 mark
    /// for every symbol, and the 65,280 others shared out by the chances.
    pub fn counts(&self, before: &[u8]) -> Vec<u64> {
        let p = self.chances(before);
        p.iter().map(|&x| 1 + (x * SHARED) as u64).collect()
    }

    /// Count symbol `b` after `before`, in every row from 0 to k known.
    pub fn learn(&mut self, before: &[u8], b: u8) {
        let known = self.k.min(before.len());
        for (o, rows) in self.rows[..=known].iter_mut().enumerate() {
            let row = rows.entry(key(before, o)).or_default();
            match row.seen.iter_mut().find(|e| e.0 == b) {
                Some(e) => e.1 += 1,
                None => row.seen.push((b, 1)),
            }
            row.total += 1;
        }
    }

    /// Learn a whole text, as both ends would while coding it.
    pub fn read(&mut self, text: &[u8]) {
        for i in 0..text.len() {
            self.learn(&text[..i], text[i]);
        }
    }

    /// What the model says about symbol `b` after `before`.
    pub fn said(&self, before: &[u8], b: u8) -> Said {
        let (mut known, mut seen, mut of) = (0, 0, 0);
        let most = self.k.min(before.len());
        for (o, rows) in self.rows[..=most].iter().enumerate() {
            let Some(row) = rows.get(&key(before, o)) else {
                break;
            };
            known = o;
            of = row.total;
            seen = row.seen.iter().find(|e| e.0 == b).map_or(0, |e| e.1);
        }
        let counts = self.counts(before);
        Said {
            known,
            seen,
            of,
            count: counts[b as usize],
            total: counts.iter().sum(),
        }
    }

    /// How many contexts of exactly `o` symbols have a row.
    pub fn contexts(&self, o: usize) -> usize {
        self.rows.get(o).map_or(0, HashMap::len)
    }
}

/// Code `text` with `model`, learning as it goes: each byte is coded with
/// the counts of the bytes before it, and only then counted.
pub fn encode(model: &mut Adaptive, text: &[u8]) -> Digits {
    let mut e = Encoder::default();
    for i in 0..text.len() {
        let line = Counted::new(&model.counts(&text[..i])).expect("counts");
        e.encode(line.stretch(text[i] as usize), line.total());
        model.learn(&text[..i], text[i]);
    }
    e.finish()
}

/// Read `n` bytes back from `digits` with `model`, learning the same way:
/// each byte is found with the counts of the bytes before it, then counted.
pub fn decode(model: &mut Adaptive, digits: &Digits, n: u64) -> Vec<u8> {
    let mut text = Vec::new();
    let mut d = Decoder::new(digits);
    for _ in 0..n {
        let line = Counted::new(&model.counts(&text)).expect("counts");
        let b = line.find(d.target(line.total()));
        d.consume(line.stretch(b), line.total());
        model.learn(&text, b as u8);
        text.push(b as u8);
    }
    text
}

/// The file taar writes: "taar" and the letter M, the order (1 byte), the
/// text's length (8 bytes), then the coded text. No table of counts.
const MAGIC: &[u8; 5] = b"taarM";
const HEAD: usize = MAGIC.len() + 1 + 8;

/// A text written with an adaptive model of order `k`: the whole file, and
/// the coded text's length in binary digits.
pub fn compress(text: &[u8], k: usize) -> (Vec<u8>, u64) {
    let k = k.min(MAX_ORDER);
    let mut file = MAGIC.to_vec();
    file.push(k as u8);
    file.extend_from_slice(&(text.len() as u64).to_be_bytes());
    if text.is_empty() {
        return (file, 0);
    }
    let digits = encode(&mut Adaptive::new(k), text);
    file.extend_from_slice(&digits.bytes);
    (file, digits.count)
}

/// Read a file `compress` wrote and give back the text.
pub fn decompress(file: &[u8]) -> Result<Vec<u8>, String> {
    let bad = || "not a file taar ctx --encode wrote".to_string();
    if file.len() < HEAD || &file[..MAGIC.len()] != MAGIC {
        return Err(bad());
    }
    let k = file[5] as usize;
    let mut n = [0u8; 8];
    n.copy_from_slice(&file[6..HEAD]);
    let n = u64::from_be_bytes(n);
    if k > MAX_ORDER || n > 1 << 40 {
        return Err(bad());
    }
    let body = &file[HEAD..];
    if n > 0 && body.is_empty() {
        return Err(bad());
    }
    let digits = Digits {
        bytes: body.to_vec(),
        count: body.len() as u64 * 8,
    };
    Ok(decode(&mut Adaptive::new(k), &digits, n))
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    if path == "-" {
        let mut v = Vec::new();
        std::io::Read::read_to_end(&mut std::io::stdin(), &mut v)
            .map_err(|e| format!("standard input: {e}"))?;
        return Ok(v);
    }
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

/// Write a file, making its folder first if it is not there yet.
fn write(path: &str, bytes: &[u8]) -> Result<(), String> {
    if let Some(dir) = Path::new(path).parent()
        && !dir.as_os_str().is_empty()
    {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(path, bytes).map_err(|e| format!("{path}: {e}"))
}

fn name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map_or(path.to_string(), |n| n.to_string_lossy().into_owned())
}

/// The surprise of every byte of `text` by the adaptive model's counts at
/// that moment, and how many bytes were new in their longest row.
fn surprises(text: &[u8], k: usize) -> (Vec<f64>, u64) {
    let mut model = Adaptive::new(k);
    let mut bits = Vec::with_capacity(text.len());
    let mut new = 0;
    for i in 0..text.len() {
        let s = model.said(&text[..i], text[i]);
        if s.seen == 0 {
            new += 1;
        }
        bits.push(surprise(s.count, s.total).unwrap_or(f64::NAN));
        model.learn(&text[..i], text[i]);
    }
    (bits, new)
}

/// `taar ctx --encode [--order K] FILE OUT`
fn encode_file(k: usize, path: &str, out: &str) -> Result<(), String> {
    let text = read(path)?;
    let (file, digits) = compress(&text, k);
    write(out, &file)?;
    let n = text.len();
    let (bits, _) = surprises(&text, k);
    let sum: f64 = bits.iter().sum();
    println!("read: {path}, {n} bytes");
    println!(
        "model: learned as it goes, contexts of 0 to {k} bytes blended; no \
         counts at the start"
    );
    println!(
        "coded text: {digits} binary digits in {} bytes; the surprises add \
         to {sum:.1} bits",
        file.len() - HEAD
    );
    println!("by tenths of the text, each byte coded before it was counted:");
    println!("tenth    bytes  bits a byte");
    for t in 0..10 {
        let (a, b) = (n * t / 10, n * (t + 1) / 10);
        let s: f64 = bits[a..b].iter().sum();
        let avg = s / (b - a).max(1) as f64;
        println!("{:>5} {:>8}  {avg:.3}", t + 1, b - a);
    }
    println!(
        "header: {HEAD} bytes (the name, the order, the text's length); no \
         table"
    );
    println!("wrote: {out}, {} bytes", file.len());
    println!(
        "Mitali's slip: {:.3} bits a byte (order-{k} model learned as it \
         goes, arithmetic coding, nothing else stored), {}, {n} bytes",
        file.len() as f64 * 8.0 / n.max(1) as f64,
        name(path)
    );
    Ok(())
}

/// `taar ctx --decode IN OUT`
fn decode_file(path: &str, out: &str) -> Result<(), String> {
    let file = read(path)?;
    let text = decompress(&file).map_err(|e| format!("{path}: {e}"))?;
    println!(
        "read: {path}, {} bytes: order {}, then {} bytes of coded text",
        file.len(),
        file[5],
        file.len() - HEAD
    );
    write(out, &text)?;
    println!("wrote: {out}, {} bytes", text.len());
    Ok(())
}

/// `taar ctx --orders K FILE`: orders 0 to K, each coded learning as it
/// goes, beside chapter 3's count of the same text scored on itself.
fn orders(kmax: usize, path: &str) -> Result<(), String> {
    let text = read(path)?;
    let n = text.len();
    if n <= kmax {
        return Err(format!("{path}: too short for {kmax} bytes known"));
    }
    println!("learned as it goes: {path}, {n} bytes");
    println!(
        "known  contexts  new in its row      counted on itself  learned as \
         it goes"
    );
    let mut best = (0, f64::MAX);
    for k in 0..=kmax {
        let (_, new) = surprises(&text, k);
        let (file, _) = compress(&text, k);
        let mut m = Adaptive::new(k);
        m.read(&text);
        let fixed = context::count(&text, k).entropy();
        let bpb = file.len() as f64 * 8.0 / n as f64;
        if bpb < best.1 {
            best = (k, bpb);
        }
        println!(
            "{k:>5} {:>9}  {new:>7} ({:>4.1}%)  {fixed:>6.3} bits a byte   \
             {bpb:.3} bits a byte",
            m.contexts(k),
            100.0 * new as f64 / n as f64,
        );
    }
    println!(
        "Mitali's slip: {:.3} bits a byte at {} bytes known, the lowest of \
         0 to {kmax} (learned as it goes, arithmetic coding, files \
         included), {}, {n} bytes",
        best.1,
        best.0,
        name(path)
    );
    Ok(())
}

fn show(b: u8) -> String {
    match b {
        b' ' => "space".to_string(),
        b'\n' => "newline".to_string(),
        b'!'..=b'~' => (b as char).to_string(),
        _ => format!("byte {b}"),
    }
}

/// A context as the table prints it: the space as _, as chapter 3 did.
fn shown(ctx: &[u8]) -> String {
    let s: String = ctx
        .iter()
        .map(|&b| match b {
            b' ' => '_',
            b'!'..=b'~' => b as char,
            _ => '?',
        })
        .collect();
    format!("\"{s}\"")
}

/// `taar ctx [--order K] [--capitals] [--from TEXT] MESSAGE`: both ends
/// read TEXT first (if given); then MESSAGE is coded letter by letter.
fn slow(
    k: usize,
    caps: bool,
    from: Option<&str>,
    path: &str,
) -> Result<(), String> {
    let mut text = match from {
        Some(f) => read(f)?,
        None => Vec::new(),
    };
    let mut msg = read(path)?;
    // an editor ends a file with a newline: it is not part of it
    while msg.last().is_some_and(|b| *b == b'\n' || *b == b'\r') {
        msg.pop();
    }
    if caps {
        text.make_ascii_uppercase();
        msg.make_ascii_uppercase();
    }
    let mut model = Adaptive::new(k);
    model.read(&text);
    match from {
        Some(f) => println!(
            "read first, at both ends: {f}, {} bytes{}",
            text.len(),
            if caps { " (a and A as one)" } else { "" }
        ),
        None => println!("read first: nothing; the counts start empty"),
    }
    let shown_path = if path == "-" {
        "the keyboard or a pipe"
    } else {
        path
    };
    println!(
        "message: {shown_path}, {} bytes, contexts of 0 to {k} bytes",
        msg.len()
    );
    let rows = msg.len() <= 200;
    if rows {
        println!("  #  known     letter     seen       of  surprise");
    }
    let mut sum = 0.0;
    let mut new = 0;
    for i in 0..msg.len() {
        let s = model.said(&msg[..i], msg[i]);
        let bits = surprise(s.count, s.total).unwrap_or(f64::NAN);
        sum += bits;
        if s.seen == 0 {
            new += 1;
        }
        if rows {
            println!(
                "{:>3}  {:<9} {:<8} {:>6} {:>8}  {bits:>6.3} bits{}",
                i + 1,
                shown(&msg[i - s.known..i]),
                show(msg[i]),
                s.seen,
                s.of,
                if s.seen == 0 { "  new here" } else { "" }
            );
        }
        model.learn(&msg[..i], msg[i]);
    }
    let mut m = Adaptive::new(k);
    m.read(&text);
    let digits = encode(&mut m, &msg);
    let mut m = Adaptive::new(k);
    m.read(&text);
    let back = decode(&mut m, &digits, msg.len() as u64);
    println!(
        "new in their longest row: {new} of {}; every letter has a finite \
         surprise",
        msg.len()
    );
    println!(
        "read back: {} bytes, {}",
        back.len(),
        if back == msg {
            "the same as the message"
        } else {
            "different from the message"
        }
    );
    println!(
        "The telegram: {} bytes, {} binary digits ({sum:.3} bits by these \
         chances)",
        msg.len(),
        digits.count
    );
    Ok(())
}

/// `taar ctx --fixed K FILE`: the other way, chapter 5's way. Count the
/// whole file first, code it with those counts (its order-K entropy,
/// chapter 3), and send the counts too: for every row its K bytes and how
/// many entries (2 bytes), then each entry's byte and count (1 + 4 bytes),
/// chapter 5's count table once a row. Beside it, the model that learns.
fn fixed(k: usize, path: &str) -> Result<(), String> {
    let text = read(path)?;
    let n = text.len();
    if n <= k {
        return Err(format!("{path}: too short for {k} bytes known"));
    }
    let c = context::count(&text, k);
    let (mut rows, mut entries) = (0u64, 0u64);
    for row in c.rows() {
        rows += 1;
        entries += row.len() as u64;
    }
    let h = c.entropy();
    let data = (h * c.total() as f64 / 8.0).round() as u64;
    let table = rows * (k as u64 + 2) + entries * 5;
    let (file, _) = compress(&text, k);
    let both = data + table;
    let bpb = |b: u64| b as f64 * 8.0 / n as f64;
    println!("counted first: {path}, {n} bytes, {k} bytes known");
    println!("the counts: {rows} rows, {entries} entries");
    println!(
        "  the coded text with them: {:.3} bits a byte (order-{k} entropy), \
         about {data} bytes",
        h
    );
    println!(
        "  the table: {table} bytes ({rows} rows × {} + {entries} entries \
         × 5)",
        k + 2
    );
    println!("  together: {both} bytes, {:.3} bits a byte", bpb(both));
    println!(
        "learned as it goes, no table: {} bytes, {:.3} bits a byte",
        file.len(),
        bpb(file.len() as u64)
    );
    println!(
        "Mitali's slip: {:.3} bits a byte with the counts fixed and their \
         table sent, {:.3} learned as it goes, order {k}, {}, {n} bytes",
        bpb(both),
        bpb(file.len() as u64),
        name(path)
    );
    Ok(())
}

fn order(k: &str) -> Result<usize, String> {
    match k.parse::<usize>() {
        Ok(k) if k <= MAX_ORDER => Ok(k),
        _ => Err(format!("give the order as a number from 0 to {MAX_ORDER}")),
    }
}

/// `taar ctx ...`
pub fn main(args: &[String]) -> Result<(), String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let plain = |s: &str| s == "-" || !s.starts_with("--");
    let (k, rest) = match a.as_slice() {
        ["--order", k, rest @ ..] => (order(k)?, rest),
        rest => (ORDER, rest),
    };
    let (caps, rest) = match rest {
        ["--capitals", rest @ ..] => (true, rest),
        rest => (false, rest),
    };
    match (caps, rest) {
        (false, ["--encode", f, out]) if plain(f) && plain(out) => {
            encode_file(k, f, out)
        }
        (false, ["--decode", f, out]) if plain(f) && plain(out) => {
            decode_file(f, out)
        }
        (false, ["--orders", m, f]) if plain(f) => orders(order(m)?, f),
        (false, ["--fixed", m, f]) if plain(f) => fixed(order(m)?, f),
        (_, ["--from", t, m]) if plain(t) && plain(m) => {
            slow(k, caps, Some(t), m)
        }
        (_, [m]) if plain(m) => slow(k, caps, None, m),
        _ => Err(format!(
            "usage: taar ctx --encode [--order K] FILE OUT, taar ctx \
             --decode IN OUT, taar ctx --orders K FILE, taar ctx --fixed K \
             FILE, or taar ctx [--order K] [--capitals] [--from TEXT] \
             MESSAGE (K from 0 to {MAX_ORDER}; the default order is {ORDER})"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-12
    }

    #[test]
    fn eight_forms_learned_as_they_come() {
        // two messages, 0 = ARRIVED SAFELY and 1 = FATHER SERIOUS; seven 0s
        // then a 1, nothing known: the chance of each form as it comes
        let day = [0u8, 0, 0, 0, 0, 0, 0, 1];
        let want = [
            1.0 / 2.0,
            3.0 / 4.0,
            5.0 / 6.0,
            7.0 / 8.0,
            9.0 / 10.0,
            11.0 / 12.0,
            13.0 / 14.0,
            1.0 / 16.0,
        ];
        let mut m = Adaptive::of(0, 2);
        for (i, &f) in day.iter().enumerate() {
            let p = m.chances(&day[..i]);
            assert!(close(p[f as usize], want[i]), "form {}", i + 1);
            assert!(close(p[0] + p[1], 1.0));
            m.learn(&day[..i], f);
        }
    }

    #[test]
    fn the_registers_q_row_escapes_to_the_row_below() {
        // chapter 3's register, the letters after: H 4, E 4, U 4, T 2, O 2
        // (nothing known); after Q: U 4. U gets 4/5 + 1/5 × 4/16 = 17/20,
        // E, never seen after Q, 1/5 × 4/16 = 1/20
        let mut p = vec![0.0; 256];
        for (b, c) in [(b'H', 4.0), (b'E', 4.0), (b'U', 4.0)] {
            p[b as usize] = c / 16.0;
        }
        p[b'T' as usize] = 2.0 / 16.0;
        p[b'O' as usize] = 2.0 / 16.0;
        let q = Row {
            seen: vec![(b'U', 4)],
            total: 4,
        };
        blend(&mut p, &q);
        assert!(close(p[b'U' as usize], 17.0 / 20.0));
        assert!(close(p[b'E' as usize], 1.0 / 20.0));
        assert!(close(p.iter().sum::<f64>(), 1.0));
    }

    #[test]
    fn no_byte_is_ever_impossible() {
        let mut m = Adaptive::new(3);
        m.read(&b"QUQUQUQUQUQUQUQUQUQUQUQUQUQUQUQUQUQUQUQUQU".repeat(50));
        let c = m.counts(b"Q");
        let total: u64 = c.iter().sum();
        assert!(c.iter().all(|&x| x >= 1));
        assert!(total <= 1 << 16);
        // the most a byte can cost: 1 mark of at most 65,536, 16 bits
        assert!(surprise(c[b'Z' as usize], total).unwrap() <= 16.0);
    }

    #[test]
    fn files_and_back() {
        let tele = b"MANY HAPPY RETURNS OF THE DAY STOP 15 TODAY STOP \
                     BLESSINGS DADU";
        let all: Vec<u8> = (0..=255).cycle().take(3000).collect();
        for text in [
            &b""[..],
            b"A",
            b"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
            tele,
            "तार तार तार".as_bytes(),
            &all,
        ] {
            for k in [0, 1, 4, 8] {
                let (file, _) = compress(text, k);
                assert_eq!(decompress(&file).unwrap(), text, "order {k}");
            }
        }
        assert!(decompress(b"taarA").is_err());
        assert!(decompress(b"taarM\x10\0\0\0\0\0\0\0\x05").is_err());
    }

    #[test]
    fn both_ends_read_the_same_text_first() {
        let book = b"STOP STOP ARRIVED SAFELY STOP SEND MONEY STOP".repeat(20);
        let msg = b"ARRIVED STOP";
        let mut a = Adaptive::new(4);
        a.read(&book);
        let d = encode(&mut a, msg);
        let mut b = Adaptive::new(4);
        b.read(&book);
        assert_eq!(decode(&mut b, &d, msg.len() as u64), msg);
        // the book makes the message cheaper than starting empty
        let alone = encode(&mut Adaptive::new(4), msg);
        assert!(d.count < alone.count);
    }

    #[test]
    fn a_row_remembers_what_it_saw() {
        let mut m = Adaptive::new(2);
        m.read(b"TOTOTO");
        let s = m.said(b"XTO", b'T');
        assert_eq!((s.known, s.seen, s.of), (2, 2, 2));
        assert_eq!(m.contexts(2), 2); // "TO" and "OT"
    }
}
