//! Paying for the wrong guess (chapter 7): a text coded with chances that
//! were counted from something else. The coder spends what the surprises
//! by those chances add up to: the cross-entropy. The text's own shares
//! would have spent its entropy (chapter 2). The difference, the extra
//! bits the wrong chances cost, is the KL divergence.
//!
//!   taar xent [--capitals | --lines] [--nats] BOOK TEXT
//!       TEXT coded with BOOK's counts (chapter 5's counted model), symbol
//!       by symbol, beside TEXT's own shares
//!   taar xent --order K [--held-out] [--nats] BOOK TEXT
//!       TEXT's bytes coded with chapter 6's model after it read BOOK, the
//!       model fixed; --held-out reads BOOK's first 90% and codes TEXT's
//!       last 10% (code/data/README.md)
//!   taar xent --untrained [--nats] TEXT
//!       TEXT's bytes coded by a model that has read nothing

use std::collections::BTreeMap;
use std::path::Path;

use crate::arith::{self, Counted, Decoder, Encoder, Model};
use crate::data::split_point;
use crate::entropy::{self, Unit, entropy};
use crate::huffman::Digits;
use crate::model::Adaptive;
use crate::surprise::surprise;

/// One bit is ln 2 nats: the natural log of 2, 0.6931.
pub const NATS_A_BIT: f64 = std::f64::consts::LN_2;
/// One nat is log₂ e bits: 1.4427.
pub const BITS_A_NAT: f64 = std::f64::consts::LOG2_E;

/// The cross-entropy, in bits a symbol: each symbol's surprise by the
/// model's counts, log₂(model total / model count), weighted by the
/// symbol's share of the text, and added. `text` and `model` count the
/// same symbols in the same order. None if the text has a symbol the
/// model never saw: its surprise is no finite number (chapter 1).
pub fn cross_entropy(text: &[u64], model: &[u64]) -> Option<f64> {
    let n: u64 = text.iter().sum();
    let m: u64 = model.iter().sum();
    let mut h = 0.0;
    for (&seen, &q) in text.iter().zip(model) {
        if seen > 0 {
            h += seen as f64 / n as f64 * surprise(q, m)?;
        }
    }
    Some(h)
}

/// The KL divergence, in bits a symbol: the cross-entropy minus the
/// text's entropy, the extra the model's chances cost over the text's own
/// shares. Kullback and Leibler 1951. Never below 0: no code beats the
/// entropy (chapter 4's source coding theorem).
pub fn kl(text: &[u64], model: &[u64]) -> Option<f64> {
    let extra = cross_entropy(text, model)? - entropy(text);
    // the two sums round in their last digit; equal chances give 0
    Some(if extra.abs() < 1e-12 { 0.0 } else { extra })
}

/// Bits a symbol as nats a symbol: the same size on the natural log's
/// ruler, which counts factors of e (2.718...) in place of factors of 2.
pub fn nats(bits: f64) -> f64 {
    bits * NATS_A_BIT
}

/// What a model's fixed chances cost a text of bytes: the coder's digits
/// and the surprises added.
pub struct Cost {
    pub digits: Digits,
    pub bits: f64,
}

/// Code `text` with `model`'s chances, the model fixed: each byte by the
/// counts after the bytes before it, and nothing learned from the text.
/// Both ends hold the same fixed model, so the far end reads it back.
pub fn encode_fixed(model: &Adaptive, text: &[u8]) -> Cost {
    let mut e = Encoder::default();
    let mut bits = 0.0;
    for i in 0..text.len() {
        let line = Counted::new(&model.counts(&text[..i])).expect("counts");
        let (a, b) = line.stretch(text[i] as usize);
        e.encode((a, b), line.total());
        bits += surprise(b - a, line.total()).expect("every byte has a mark");
    }
    Cost {
        digits: e.finish(),
        bits,
    }
}

/// Read `n` bytes back with the same fixed model.
pub fn decode_fixed(model: &Adaptive, digits: &Digits, n: u64) -> Vec<u8> {
    let mut text = Vec::with_capacity(n as usize);
    let mut d = Decoder::new(digits);
    for _ in 0..n {
        let line = Counted::new(&model.counts(&text)).expect("counts");
        let b = line.find(d.target(line.total()));
        d.consume(line.stretch(b), line.total());
        text.push(b as u8);
    }
    text
}

/// The surprises added, without coding: for the text the model read.
pub fn bits_fixed(model: &Adaptive, text: &[u8]) -> f64 {
    (0..text.len())
        .map(|i| {
            let c = model.counts(&text[..i]);
            let total: u64 = c.iter().sum();
            surprise(c[text[i] as usize], total).expect("every byte")
        })
        .sum()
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

fn name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map_or(path.to_string(), |n| n.to_string_lossy().into_owned())
}

/// A symbol as the tables print it, as chapter 2's tables do.
fn show(sym: &[u8], unit: Unit) -> String {
    match (sym, unit) {
        (_, Unit::Line) => String::from_utf8_lossy(sym).into_owned(),
        ([b' '], _) => "space".to_string(),
        ([b'\n'], _) => "newline".to_string(),
        ([b @ b'!'..=b'~'], _) => (*b as char).to_string(),
        ([b], _) => format!("byte {b}"),
        (_, _) => "(not printable)".to_string(),
    }
}

/// The loss line: the cross-entropy in nats, as training code prints it.
fn loss_line(bits: f64, one: &str) {
    println!(
        "loss: {bits:.3} × {NATS_A_BIT:.4} = {:.3} nats a {one} (the \
         cross-entropy in nats)",
        nats(bits)
    );
}

/// At most this many different symbols get a row each.
const ROWS: usize = 40;

/// `taar xent [--capitals | --lines] [--nats] BOOK TEXT`
fn counted(
    unit: Unit,
    show_nats: bool,
    book: &str,
    path: &str,
) -> Result<(), String> {
    let b = read(book)?;
    let mut t = read(path)?;
    // a message of one line (the telegram): the newline an editor ends the
    // file with is not part of it; a longer text keeps every byte
    let lines = t.iter().filter(|&&c| c == b'\n').count();
    if unit != Unit::Line && lines <= 1 {
        while t.last().is_some_and(|c| *c == b'\n' || *c == b'\r') {
            t.pop();
        }
    }
    let in_book =
        entropy::count(&b, unit).map_err(|e| format!("{book}: {e}"))?;
    let in_text =
        entropy::count(&t, unit).map_err(|e| format!("{path}: {e}"))?;
    if in_text.is_empty() {
        return Err(format!("{path}: nothing to code"));
    }
    // one list of symbols for both: the text's first (most seen first),
    // then the ones only the book has
    let mut syms: Vec<Vec<u8>> = in_text.iter().map(|c| c.0.clone()).collect();
    let book_n: BTreeMap<&[u8], u64> =
        in_book.iter().map(|(s, n)| (s.as_slice(), *n)).collect();
    let text_n: BTreeMap<&[u8], u64> =
        in_text.iter().map(|(s, n)| (s.as_slice(), *n)).collect();
    for (s, _) in &in_book {
        if !text_n.contains_key(s.as_slice()) {
            syms.push(s.clone());
        }
    }
    let p: Vec<u64> = syms
        .iter()
        .map(|s| text_n.get(s.as_slice()).copied().unwrap_or(0))
        .collect();
    let q: Vec<u64> = syms
        .iter()
        .map(|s| book_n.get(s.as_slice()).copied().unwrap_or(0))
        .collect();
    let n: u64 = p.iter().sum();
    let m: u64 = q.iter().sum();
    let (one, many) = match unit {
        Unit::Line => ("message", "messages"),
        Unit::Char => ("character", "characters"),
        _ => ("byte", "bytes"),
    };
    let caps = if unit == Unit::Capital {
        " (a and A as one)"
    } else {
        ""
    };
    println!(
        "book: {book}, {m} {many}{caps}, {} different",
        in_book.len()
    );
    println!(
        "text: {path}, {n} {many}{caps}, {} different",
        in_text.len()
    );
    let rows = in_text.len() <= ROWS;
    if rows {
        println!(
            "   #  times  share   own surprise  in book    book's surprise  \
             extra"
        );
    }
    let mut never = 0;
    for (i, s) in syms.iter().enumerate().take(in_text.len()) {
        let own = surprise(p[i], n).unwrap_or(f64::NAN);
        let theirs = surprise(q[i], m);
        if theirs.is_none() {
            never += 1;
        }
        if rows {
            let (b_s, extra) = match theirs {
                Some(x) => {
                    (format!("{x:>6.3} bits"), format!("{:>+7.3}", x - own))
                }
                None => ("never seen ".to_string(), "no number".to_string()),
            };
            println!(
                "{:>4} {:>6}  {:.3}  {own:>6.3} bits  {:>8}   {b_s}      \
                 {extra}  {}",
                i + 1,
                p[i],
                p[i] as f64 / n as f64,
                q[i],
                show(s, unit)
            );
        }
    }
    let h = entropy(&p);
    println!(
        "entropy:       {h:.3} bits a {one} (the text by its own shares), \
         {:.3} bits in all",
        h * n as f64
    );
    let name_b = name(book);
    let Some(x) = cross_entropy(&p, &q) else {
        println!(
            "cross-entropy: no finite number: {never} of the text's {} \
             different {many} never appear in {name_b}",
            in_text.len()
        );
        println!(
            "Mitali's slip: no finite number of bits a {one} by the chances \
             of {name_b}: {never} {} never seen there, {}",
            if never == 1 { one } else { many },
            name(path)
        );
        return Ok(());
    };
    let k = kl(&p, &q).unwrap_or(f64::NAN);
    println!(
        "cross-entropy: {x:.3} bits a {one} (the text by the book's chances), \
         {:.3} bits in all",
        x * n as f64
    );
    println!(
        "KL divergence: {k:.3} bits a {one} (the extra: cross-entropy − \
         entropy), {:.3} bits in all",
        k * n as f64
    );
    if show_nats {
        loss_line(x, one);
    }
    // the two files, as the coder writes them (tables left out)
    let index: BTreeMap<&[u8], usize> = syms
        .iter()
        .enumerate()
        .map(|(i, s)| (s.as_slice(), i))
        .collect();
    let msg: Vec<usize> = entropy::symbols(&t, unit)
        .map_err(|e| format!("{path}: {e}"))?
        .iter()
        .map(|s| index[s.as_slice()])
        .collect();
    let theirs = Counted::new(&q)?;
    let ours = Counted::new(&p)?;
    let d1 = arith::encode(&theirs, &msg);
    let d0 = arith::encode(&ours, &msg);
    println!(
        "coded with the book's counts: {} binary digits; with its own \
         counts: {}; {} more",
        d1.count,
        d0.count,
        d1.count as i64 - d0.count as i64
    );
    let back = arith::decode(&theirs, &d1, msg.len() as u64);
    println!(
        "read back with the book's counts: {} {many}, {}",
        back.len(),
        if back == msg {
            "the same as the text"
        } else {
            "different from the text"
        }
    );
    println!(
        "Mitali's slip: {x:.3} bits a {one} (cross-entropy, the chances of \
         {name_b}), {}, {n} {many}; {k:.3} above its entropy of {h:.3} (KL \
         divergence)",
        name(path)
    );
    Ok(())
}

/// `taar xent --order K [--held-out] [--nats] BOOK TEXT` and
/// `taar xent --untrained [--nats] TEXT`
fn fixed(
    k: usize,
    held_out: bool,
    show_nats: bool,
    book: Option<&str>,
    path: &str,
) -> Result<(), String> {
    let mut model = Adaptive::new(k);
    let mut read_part = Vec::new();
    match book {
        Some(bk) => {
            let b = read(bk)?;
            read_part = if held_out {
                b[..split_point(&b)].to_vec()
            } else {
                b
            };
            model.read(&read_part);
            let known = match k {
                0 => "no bytes known".to_string(),
                1 => "up to 1 byte known".to_string(),
                _ => format!("up to {k} bytes known"),
            };
            println!(
                "model: chapter 6's, {known}, after reading {bk}{}, {} bytes; \
                 fixed: it learns nothing from the text",
                if held_out { " (its first 90%)" } else { "" },
                read_part.len()
            );
        }
        None => println!(
            "model: chapter 6's, after reading nothing: every byte has 256 \
             marks of 65,536, a chance of 1/256"
        ),
    }
    let all = read(path)?;
    let text = if held_out {
        &all[split_point(&all)..]
    } else {
        &all[..]
    };
    let n = text.len();
    if n == 0 {
        return Err(format!("{path}: nothing to code"));
    }
    println!(
        "text: {path}{}, {n} bytes",
        if held_out {
            " (its last 10%, the held-out text)"
        } else {
            ""
        }
    );
    let cost = encode_fixed(&model, text);
    println!(
        "coded with the model's chances: {} binary digits; the surprises \
         add to {:.1} bits",
        cost.digits.count, cost.bits
    );
    let x = cost.bits / n as f64;
    println!(
        "cross-entropy: {x:.3} bits a byte (the text by the model's chances)"
    );
    let mut own = [0u64; 256];
    for &b in text {
        own[b as usize] += 1;
    }
    let h = entropy(&own);
    if k == 0 {
        let d0 = arith::encode(
            &Counted::new(&own)?,
            &text.iter().map(|&b| b as usize).collect::<Vec<_>>(),
        );
        println!(
            "entropy:       {h:.3} bits a byte (the text by its own shares); \
             coded with its own counts: {} binary digits",
            d0.count
        );
        println!(
            "KL divergence: {:.3} bits a byte (the extra: cross-entropy − \
             entropy); in digits, ({} − {}) / {n} = {:.3}",
            x - h,
            cost.digits.count,
            d0.count,
            (cost.digits.count as f64 - d0.count as f64) / n as f64
        );
    }
    let mut on_read = None;
    if held_out && !read_part.is_empty() {
        let r = bits_fixed(&model, &read_part) / read_part.len() as f64;
        println!(
            "on the text it read: {r:.3} bits a byte, {} bytes",
            read_part.len()
        );
        on_read = Some(r);
    }
    if show_nats {
        loss_line(x, "byte");
        if let Some(r) = on_read {
            println!(
                "loss on the text it read: {:.3} nats a byte; on the held-out \
                 text: {:.3}",
                nats(r),
                nats(x)
            );
        }
    }
    let back = decode_fixed(&model, &cost.digits, n as u64);
    println!(
        "read back: {} bytes, {}",
        back.len(),
        if back == text {
            "the same as the text"
        } else {
            "different from the text"
        }
    );
    let whose = match book {
        Some(b) => format!("the chances of {}", name(b)),
        None => "a model that read nothing".to_string(),
    };
    let nat = if show_nats {
        format!(", {:.3} nats", nats(x))
    } else {
        String::new()
    };
    println!(
        "Mitali's slip: {x:.3} bits a byte{nat} (cross-entropy, {whose}, \
         order {k}, fixed), {}{}, {n} bytes{}",
        name(path),
        if held_out { " held-out" } else { "" },
        if k == 0 {
            format!("; {:.3} above its entropy (KL divergence)", x - h)
        } else {
            String::new()
        }
    );
    Ok(())
}

fn order(k: &str) -> Result<usize, String> {
    match k.parse::<usize>() {
        Ok(k) if k <= crate::context::MAX_ORDER => Ok(k),
        _ => Err(format!(
            "give the order as a number from 0 to {}",
            crate::context::MAX_ORDER
        )),
    }
}

/// `taar xent ...`
pub fn main(args: &[String]) -> Result<(), String> {
    let mut a: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut take = |flag: &str| -> bool {
        match a.iter().position(|x| *x == flag) {
            Some(i) => {
                a.remove(i);
                true
            }
            None => false,
        }
    };
    let nats = take("--nats");
    let held = take("--held-out");
    let untrained = take("--untrained");
    let caps = take("--capitals");
    let lines = take("--lines");
    let plain = |s: &str| s == "-" || !s.starts_with("--");
    let usage = || {
        "usage: taar xent [--capitals | --lines] [--nats] BOOK TEXT, taar \
         xent --order K [--held-out] [--nats] BOOK TEXT, or taar xent \
         --untrained [--nats] TEXT"
            .to_string()
    };
    match a.as_slice() {
        ["--order", k, b, t] if plain(b) && plain(t) && !caps && !lines => {
            fixed(order(k)?, held, nats, Some(b), t)
        }
        [t] if untrained && plain(t) && !held && !caps && !lines => {
            fixed(0, false, nats, None, t)
        }
        [b, t] if plain(b) && plain(t) && !held && !untrained => {
            let unit = match (caps, lines) {
                (true, false) => Unit::Capital,
                (false, true) => Unit::Line,
                (false, false) => Unit::Byte,
                _ => return Err(usage()),
            };
            counted(unit, nats, b, t)
        }
        _ => Err(usage()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    // Gopal dadu's day of 8 forms and the cloth market's day, in the order
    // ARRIVED SAFELY, MANY HAPPY RETURNS, SEND MONEY, FATHER SERIOUS
    const FAMILY: [u64; 4] = [4, 2, 1, 1];
    const MARKET: [u64; 4] = [2, 1, 4, 1];

    #[test]
    fn the_right_book_costs_the_entropy() {
        assert!(close(cross_entropy(&FAMILY, &FAMILY).unwrap(), 1.75));
        assert_eq!(kl(&FAMILY, &FAMILY), Some(0.0));
    }

    #[test]
    fn the_wrong_book_costs_more() {
        assert!(close(cross_entropy(&FAMILY, &MARKET).unwrap(), 2.25));
        assert!(close(kl(&FAMILY, &MARKET).unwrap(), 0.5));
    }

    #[test]
    fn the_other_way_round_costs_something_else() {
        assert!(close(cross_entropy(&MARKET, &FAMILY).unwrap(), 2.375));
        assert!(close(kl(&MARKET, &FAMILY).unwrap(), 0.625));
    }

    #[test]
    fn a_message_the_book_never_saw_has_no_finite_price() {
        assert_eq!(cross_entropy(&[3, 1], &[4, 0]), None);
        // a symbol the book has and the text does not costs the text nothing
        assert!(close(cross_entropy(&[4, 0], &[1, 1]).unwrap(), 1.0));
    }

    #[test]
    fn eight_bits_are_5_545_nats() {
        assert!((nats(8.0) - 5.545).abs() < 0.0005);
        assert!(close(nats(8.0), (256f64).ln()));
        assert!(close(nats(1.0) * BITS_A_NAT, 1.0));
    }

    #[test]
    fn a_model_that_read_nothing_costs_8_bits_a_byte() {
        let m = Adaptive::new(0);
        let text = b"MANY HAPPY RETURNS OF THE DAY";
        let c = encode_fixed(&m, text);
        assert!(close(c.bits, 8.0 * text.len() as f64));
        assert_eq!(decode_fixed(&m, &c.digits, text.len() as u64), text);
    }

    #[test]
    fn a_fixed_model_reads_back_another_language() {
        let mut m = Adaptive::new(4);
        m.read(
            b"STOP ARRIVED SAFELY STOP SEND MONEY STOP "
                .repeat(30)
                .as_slice(),
        );
        let hindi = "तार भेजो तार आया".as_bytes();
        let c = encode_fixed(&m, hindi);
        assert_eq!(decode_fixed(&m, &c.digits, hindi.len() as u64), hindi);
        // bytes the model never read: dearer than the 8 of no model at all
        assert!(c.bits / hindi.len() as f64 > 8.0);
        // and the coder within 2 digits of the surprises
        assert!((c.digits.count as f64) < c.bits + 2.01);
    }
}
