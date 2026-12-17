//! Arithmetic coding (chapter 5): a whole message as one stretch of a
//! number line. Each symbol cuts the stretch by its share, and the coder
//! writes the binary digits that name where the last stretch lies. The
//! coder works in whole numbers only, so it gives the same digits on every
//! machine, and it knows nothing about letters: a model hands it counts.
//!
//!   taar arith [--capitals | --lines] TEXT [MESSAGE]
//!                            MESSAGE (or TEXT itself) coded by TEXT's
//!                            counts, symbol by symbol, and read back
//!   taar arith --encode FILE OUT    FILE coded with its own counts
//!   taar arith --decode IN OUT      and read back

use std::collections::BTreeMap;
use std::path::Path;

use crate::entropy::{self, Unit};
use crate::huffman::Digits;
use crate::surprise::surprise;

/// The model's side of the split: chances as whole-number counts. The
/// coder asks only for a total and for stretches of it; what a symbol
/// stands for (a byte, a letter, a form) it never learns.
pub trait Model {
    /// All the counts added: the number line's length, in counts.
    fn total(&self) -> u64;
    /// Symbol `s`'s stretch of the line, from count `low` up to (not
    /// including) count `high`.
    fn stretch(&self, s: usize) -> (u64, u64);
    /// The symbol whose stretch holds count `c` (0 <= c < total).
    fn find(&self, c: u64) -> usize;
}

/// The ruler the coder works on: marks 0 to 2^32 - 1, whole numbers only.
const TOP: u64 = (1 << 32) - 1;
const HALF: u64 = 1 << 31;
const QUARTER: u64 = 1 << 30;
/// The largest total a model may give: even after the stretch has shrunk
/// as far as the coder lets it (just over a quarter of the ruler), every
/// count still gets at least one mark of its own.
pub const MAX_TOTAL: u64 = QUARTER;

/// A fixed model, counted once: symbol `s` has `counts[s]`, and its
/// stretch starts where the counts before it end.
pub struct Counted {
    starts: Vec<u64>,
}

impl Counted {
    pub fn new(counts: &[u64]) -> Result<Counted, String> {
        let mut starts = vec![0];
        for &n in counts {
            starts.push(starts[starts.len() - 1] + n);
        }
        let total = starts[counts.len()];
        if total == 0 || total > MAX_TOTAL {
            return Err(format!(
                "the counts add up to {total}: taar arith \
                                codes 1 to {MAX_TOTAL} symbols"
            ));
        }
        Ok(Counted { starts })
    }
}

impl Model for Counted {
    fn total(&self) -> u64 {
        self.starts[self.starts.len() - 1]
    }
    fn stretch(&self, s: usize) -> (u64, u64) {
        (self.starts[s], self.starts[s + 1])
    }
    fn find(&self, c: u64) -> usize {
        // the last stretch that starts at or below c (an empty stretch,
        // a count of 0, never holds c)
        self.starts.partition_point(|&start| start <= c) - 1
    }
}

/// The encoder. `low` and `high` are the first and last marks of the
/// stretch still open; `waiting` counts the digits that wait for the next
/// one (the stretch straddled the middle when they were due).
pub struct Encoder {
    low: u64,
    high: u64,
    waiting: u64,
    pub digits: Digits,
}

impl Default for Encoder {
    fn default() -> Encoder {
        Encoder {
            low: 0,
            high: TOP,
            waiting: 0,
            digits: Digits::default(),
        }
    }
}

impl Encoder {
    /// Narrow the stretch to `(a, b)` of `total` counts, then write every
    /// digit that is settled: once both ends lie in the same half, the
    /// next digit cannot change, so it is written and the half is
    /// stretched to the whole ruler.
    /// A model must give `a < b <= total <= MAX_TOTAL`.
    pub fn encode(&mut self, (a, b): (u64, u64), total: u64) {
        assert!(
            a < b && b <= total && total <= MAX_TOTAL,
            "a stretch the coder cannot cut"
        );
        let width = self.high - self.low + 1;
        self.high = self.low + width * b / total - 1;
        self.low += width * a / total;
        loop {
            if self.high < HALF {
                self.write(0); // both ends in the lower half
            } else if self.low >= HALF {
                self.write(1); // both ends in the upper half
                self.low -= HALF;
                self.high -= HALF;
            } else if self.low >= QUARTER && self.high < HALF + QUARTER {
                // close around the middle: the digit is not settled yet;
                // zoom on the middle and remember one digit waiting
                // (Witten, Neal and Cleary 1987: bits to follow)
                self.waiting += 1;
                self.low -= QUARTER;
                self.high -= QUARTER;
            } else {
                break;
            }
            self.low *= 2;
            self.high = 2 * self.high + 1;
        }
    }

    /// Write a settled digit, then the waiting ones: each is its opposite.
    fn write(&mut self, d: u64) {
        self.digits.push(d, 1);
        for _ in 0..self.waiting {
            self.digits.push(1 - d, 1);
        }
        self.waiting = 0;
    }

    /// End the message: two more digits name a stretch that lies inside
    /// the last one, whatever digits come after them.
    pub fn finish(mut self) -> Digits {
        self.waiting += 1;
        self.write(if self.low < QUARTER { 0 } else { 1 });
        self.digits
    }
}

/// The decoder: the same narrowing as the encoder, step for step, with
/// `value` the 32 digits read so far, which always lie inside the stretch.
pub struct Decoder<'a> {
    low: u64,
    high: u64,
    value: u64,
    digits: &'a Digits,
    next: u64,
}

impl<'a> Decoder<'a> {
    /// A decoder at the start of `digits`, its first 32 digits read.
    pub fn new(digits: &'a Digits) -> Decoder<'a> {
        let mut d = Decoder {
            low: 0,
            high: TOP,
            value: 0,
            digits,
            next: 0,
        };
        for _ in 0..32 {
            d.value = 2 * d.value + d.digit();
        }
        d
    }

    /// The next digit; past the end of the coded text, zeros.
    fn digit(&mut self) -> u64 {
        let d = if self.next < self.digits.count {
            self.digits.get(self.next)
        } else {
            0
        };
        self.next += 1;
        d
    }

    /// The count, out of `total`, where the digits read so far point.
    pub fn target(&self, total: u64) -> u64 {
        let width = self.high - self.low + 1;
        ((self.value - self.low + 1) * total - 1) / width
    }

    /// Narrow to the stretch the model found, as the encoder did.
    pub fn consume(&mut self, (a, b): (u64, u64), total: u64) {
        let width = self.high - self.low + 1;
        self.high = self.low + width * b / total - 1;
        self.low += width * a / total;
        loop {
            if self.high < HALF {
            } else if self.low >= HALF {
                self.low -= HALF;
                self.high -= HALF;
                self.value -= HALF;
            } else if self.low >= QUARTER && self.high < HALF + QUARTER {
                self.low -= QUARTER;
                self.high -= QUARTER;
                self.value -= QUARTER;
            } else {
                break;
            }
            self.low *= 2;
            self.high = 2 * self.high + 1;
            self.value = 2 * self.value + self.digit();
        }
    }
}

/// A message of symbols, coded with a model's counts.
pub fn encode(model: &impl Model, message: &[usize]) -> Digits {
    let mut e = Encoder::default();
    for &s in message {
        e.encode(model.stretch(s), model.total());
    }
    e.finish()
}

/// `n` symbols read back from `digits` with the same model.
pub fn decode(model: &impl Model, digits: &Digits, n: u64) -> Vec<usize> {
    let mut d = Decoder::new(digits);
    let total = model.total();
    let mut out = Vec::with_capacity(n as usize);
    for _ in 0..n {
        let s = model.find(d.target(total));
        d.consume(model.stretch(s), total);
        out.push(s);
    }
    out
}

/// The file taar writes: "taar" and the letter A, how many different
/// bytes the text has (2 bytes), each of them with its count (1 byte and
/// 4), then the coded text. The counts add up to the text's length.
const MAGIC: &[u8; 5] = b"taarA";

/// A text written with its own counts: the whole file, and the coded
/// text's length in binary digits.
pub fn compress(text: &[u8]) -> Result<(Vec<u8>, u64), String> {
    let mut counts = [0u64; 256];
    for &b in text {
        counts[b as usize] += 1;
    }
    let used: Vec<usize> = (0..256).filter(|&s| counts[s] > 0).collect();
    let mut file = MAGIC.to_vec();
    file.extend_from_slice(&(used.len() as u16).to_be_bytes());
    for &s in &used {
        file.push(s as u8);
        file.extend_from_slice(&(counts[s] as u32).to_be_bytes());
    }
    if text.is_empty() {
        return Ok((file, 0));
    }
    let model = Counted::new(&counts)?;
    let message: Vec<usize> = text.iter().map(|&b| b as usize).collect();
    let digits = encode(&model, &message);
    file.extend_from_slice(&digits.bytes);
    Ok((file, digits.count))
}

/// Read a file `compress` wrote and give back the text.
pub fn decompress(file: &[u8]) -> Result<Vec<u8>, String> {
    let bad = || "not a file taar arith --encode wrote".to_string();
    if file.len() < MAGIC.len() + 2 || &file[..MAGIC.len()] != MAGIC {
        return Err(bad());
    }
    let kinds = u16::from_be_bytes([file[5], file[6]]) as usize;
    let head = MAGIC.len() + 2 + 5 * kinds;
    if kinds > 256 || file.len() < head {
        return Err(bad());
    }
    let mut counts = [0u64; 256];
    for row in file[MAGIC.len() + 2..head].chunks(5) {
        let n = u32::from_be_bytes([row[1], row[2], row[3], row[4]]);
        counts[row[0] as usize] = n as u64;
    }
    let n: u64 = counts.iter().sum();
    if n == 0 {
        return Ok(Vec::new());
    }
    let model = Counted::new(&counts)?;
    let body = &file[head..];
    let digits = Digits {
        bytes: body.to_vec(),
        count: body.len() as u64 * 8,
    };
    Ok(decode(&model, &digits, n)
        .into_iter()
        .map(|s| s as u8)
        .collect())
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

/// Digits as 0s and 1s, from digit `from` to digit `to`.
fn spell(d: &Digits, from: u64, to: u64) -> String {
    (from..to)
        .map(|i| if d.get(i) == 1 { '1' } else { '0' })
        .collect()
}

/// At most this many symbols get a row each; a longer message, a summary.
const ROWS: usize = 200;

/// `taar arith [--capitals | --lines] TEXT [MESSAGE]`: MESSAGE (TEXT if
/// none) coded with TEXT's counts, symbol by symbol, then read back.
fn slow(unit: Unit, path: &str, message: Option<&str>) -> Result<(), String> {
    let text = read(path)?;
    let counted =
        entropy::count(&text, unit).map_err(|e| format!("{path}: {e}"))?;
    let counts: Vec<u64> = counted.iter().map(|c| c.1).collect();
    let model = Counted::new(&counts).map_err(|e| format!("{path}: {e}"))?;
    let total = model.total();
    let index: BTreeMap<&[u8], usize> = counted
        .iter()
        .enumerate()
        .map(|(i, (s, _))| (s.as_slice(), i))
        .collect();
    let (one, many) = match unit {
        Unit::Line => ("message", "messages"),
        _ => ("byte", "bytes"),
    };
    let caps = if unit == Unit::Capital {
        " (a and A as one)"
    } else {
        ""
    };
    println!(
        "counted: {path}, {total} {many}{caps}, {} different",
        counted.len()
    );
    let (mpath, mut msg) = match message {
        Some(m) => (m, read(m)?),
        None => (path, text.clone()),
    };
    if message.is_some() {
        // an editor ends a file with a newline: it is not part of it
        while msg.last().is_some_and(|b| *b == b'\n' || *b == b'\r') {
            msg.pop();
        }
    }
    let syms =
        entropy::symbols(&msg, unit).map_err(|e| format!("{mpath}: {e}"))?;
    let mut message_ix = Vec::with_capacity(syms.len());
    for (i, s) in syms.iter().enumerate() {
        match index.get(s.as_slice()) {
            Some(&ix) => message_ix.push(ix),
            None => {
                return Err(format!(
                    "{mpath}: {one} {} ({}) was never seen in {}: it has no \
                     stretch of the line to code it in",
                    i + 1,
                    show(s, unit),
                    name(path)
                ));
            }
        }
    }
    let shown = if mpath == "-" {
        "the keyboard or a pipe"
    } else {
        mpath
    };
    println!("message: {shown}, {} {many}", syms.len());
    let rows = syms.len() <= ROWS;
    let w = if unit == Unit::Line { 31 } else { 8 };
    if rows {
        println!(
            "  #  {:<w$}    seen  surprise     bits so far  digits  written",
            if unit == Unit::Line {
                "message"
            } else {
                "letter"
            }
        );
    }
    let mut e = Encoder::default();
    let mut bits = 0.0;
    for (i, &s) in message_ix.iter().enumerate() {
        let (a, b) = model.stretch(s);
        let before = e.digits.count;
        e.encode((a, b), total);
        let sur = surprise(b - a, total).unwrap_or(f64::NAN);
        bits += sur;
        if rows {
            let mut new = spell(&e.digits, before, e.digits.count);
            if e.waiting > 0 {
                new.push_str(&format!(" (+{} waiting)", e.waiting));
            }
            let line = format!(
                "{:>3}  {:<w$} {:>7}  {sur:>6.3} bits  {bits:>10.3}  {:>6}  {new}",
                i + 1,
                show(&syms[i], unit),
                b - a,
                e.digits.count
            );
            println!("{}", line.trim_end());
        }
    }
    let before = e.digits.count;
    let waiting = e.waiting;
    let digits = e.finish();
    let was = if waiting == 0 {
        "none waiting".to_string()
    } else {
        format!("{waiting} was waiting")
    };
    println!(
        "the end: {} more digits, {} ({was})",
        digits.count - before,
        spell(&digits, before, digits.count)
    );
    if digits.count <= 400 {
        // 64 digits a line, so a long wire fits the page.
        let mut from = 0;
        while from < digits.count {
            let to = (from + 64).min(digits.count);
            let label = if from == 0 { "the wire:" } else { "" };
            println!("{label:<9} {}", spell(&digits, from, to));
            from = to;
        }
    }
    let back = decode(&model, &digits, syms.len() as u64);
    let same = back == message_ix;
    println!(
        "read back: {} {many}, {}",
        back.len(),
        if same {
            "the same as the message"
        } else {
            "different from the message"
        }
    );
    let n = syms.len().max(1) as f64;
    println!(
        "Mitali's slip: {} binary digits for {} {many} (arithmetic coding, \
         {:.3} a {one}), {}; the surprises add to {bits:.3} bits ({:.3} a {one})",
        digits.count,
        syms.len(),
        digits.count as f64 / n,
        name(mpath),
        bits / n
    );
    Ok(())
}

/// `taar arith --encode FILE OUT`
fn encode_file(path: &str, out: &str) -> Result<(), String> {
    let text = read(path)?;
    let (file, digits) = compress(&text).map_err(|e| format!("{path}: {e}"))?;
    write(out, &file)?;
    let kinds = u16::from_be_bytes([file[5], file[6]]) as usize;
    let head = MAGIC.len() + 2 + 5 * kinds;
    let body = file.len() - head;
    let mut counts = [0u64; 256];
    for &b in &text {
        counts[b as usize] += 1;
    }
    let total = text.len() as u64;
    let h: f64 = counts
        .iter()
        .filter_map(|&n| surprise(n, total).map(|s| n as f64 * s))
        .sum();
    println!("read: {path}, {total} bytes, {kinds} different");
    println!("model: each byte by its own count in the file (order-0)");
    let pad = body as u64 * 8 - digits;
    println!(
        "coded text: {digits} binary digits in {body} bytes (the last byte \
         padded with {pad} {})",
        if pad == 1 { "zero" } else { "zeros" }
    );
    println!(
        "the surprises add to {h:.1} bits: the coded text is {:.1} binary \
         digits more",
        digits as f64 - h
    );
    println!(
        "count table: {kinds} counts, {} bytes; the name: {} bytes",
        2 + 5 * kinds,
        MAGIC.len()
    );
    println!("wrote: {out}, {} bytes", file.len());
    let n = total.max(1) as f64;
    println!(
        "Mitali's slip: {:.3} bits a byte (arithmetic coding, table \
         included), {}, {total} bytes; {:.3} without the table",
        file.len() as f64 * 8.0 / n,
        name(path),
        digits as f64 / n
    );
    Ok(())
}

/// `taar arith --decode IN OUT`
fn decode_file(path: &str, out: &str) -> Result<(), String> {
    let file = read(path)?;
    let text = decompress(&file).map_err(|e| format!("{path}: {e}"))?;
    let kinds = u16::from_be_bytes([file[5], file[6]]) as usize;
    let head = MAGIC.len() + 2 + 5 * kinds;
    println!(
        "read: {path}, {} bytes: a count table of {kinds} counts, then {} \
         bytes of coded text",
        file.len(),
        file.len() - head
    );
    write(out, &text)?;
    println!("wrote: {out}, {} bytes", text.len());
    Ok(())
}

/// `taar arith ...`
pub fn main(args: &[String]) -> Result<(), String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let plain = |s: &str| !s.starts_with("--");
    match a.as_slice() {
        ["--encode", f, out] if plain(f) && plain(out) => encode_file(f, out),
        ["--decode", f, out] if plain(f) && plain(out) => decode_file(f, out),
        rest => {
            let (unit, rest) = match rest {
                ["--capitals", rest @ ..] => (Unit::Capital, rest),
                ["--lines", rest @ ..] => (Unit::Line, rest),
                rest => (Unit::Byte, rest),
            };
            match rest {
                [t] if plain(t) => slow(unit, t, None),
                [t, m] if plain(t) => slow(unit, t, Some(m)),
                _ => Err("usage: taar arith [--capitals | --lines] TEXT \
                          [MESSAGE], taar arith --encode FILE OUT, or taar \
                          arith --decode IN OUT"
                    .to_string()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wire(d: &Digits) -> String {
        spell(d, 0, d.count)
    }

    #[test]
    fn eight_forms_are_five_digits() {
        // 7 of 8 forms ARRIVED SAFELY (symbol 0), 1 FATHER SERIOUS (symbol 1),
        // the FATHER SERIOUS last: the stretch ends at [0.3436, 0.3927), and
        // 0.01011 in binary, 0.34375, names it
        let m = Counted::new(&[7, 1]).unwrap();
        let day = [0, 0, 0, 0, 0, 0, 0, 1];
        let d = encode(&m, &day);
        assert_eq!(wire(&d), "01011");
        assert_eq!(decode(&m, &d, 8), day);
    }

    #[test]
    fn halving_shares_give_the_huffman_digits() {
        // shares 1/2, 1/4, 1/4: A A C costs 1 + 1 + 2 = 4 bits
        let m = Counted::new(&[2, 1, 1]).unwrap();
        let d = encode(&m, &[0, 0, 2]);
        assert_eq!(decode(&m, &d, 3), [0, 0, 2]);
        assert!(d.count <= 4 + 2);
    }

    #[test]
    fn a_certain_message_costs_nothing_but_the_end() {
        // one symbol only: the stretch never shrinks, no digit is settled
        let m = Counted::new(&[1000]).unwrap();
        let d = encode(&m, &[0; 1000]);
        assert_eq!(d.count, 2);
        assert_eq!(decode(&m, &d, 1000), vec![0; 1000]);
    }

    #[test]
    fn digits_wait_when_the_stretch_straddles_the_middle() {
        // two equal halves, then a stretch around the middle: the eighth
        // form sets one digit waiting
        let m = Counted::new(&[7, 1]).unwrap();
        let mut e = Encoder::default();
        for s in [0, 0, 0, 0, 0, 0, 0] {
            e.encode(m.stretch(s), m.total());
        }
        e.encode(m.stretch(1), m.total());
        assert_eq!(e.waiting, 1);
        assert_eq!(wire(&e.digits), "01");
    }

    #[test]
    fn within_two_digits_of_the_surprises() {
        let counts = [50u64, 30, 15, 4, 1];
        let m = Counted::new(&counts).unwrap();
        let mut msg = Vec::new();
        for (s, &n) in counts.iter().enumerate() {
            msg.extend(std::iter::repeat_n(s, n as usize));
        }
        // a fixed shuffle, so the symbols are mixed
        let mut x = 12345u64;
        for i in (1..msg.len()).rev() {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            msg.swap(i, (x >> 33) as usize % (i + 1));
        }
        let bits: f64 =
            msg.iter().map(|&s| (100.0 / counts[s] as f64).log2()).sum();
        let d = encode(&m, &msg);
        assert_eq!(decode(&m, &d, msg.len() as u64), msg);
        assert!((d.count as f64) < bits + 2.01);
        assert!((d.count as f64) > bits - 0.01);
    }

    #[test]
    fn a_file_and_back() {
        for text in [
            &b""[..],
            b"A",
            b"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
            b"MANY HAPPY RETURNS OF THE DAY STOP 15 TODAY STOP",
            "तार".as_bytes(),
        ] {
            let (file, _) = compress(text).unwrap();
            assert_eq!(decompress(&file).unwrap(), text);
        }
        let all: Vec<u8> = (0..=255).cycle().take(5000).collect();
        let (file, _) = compress(&all).unwrap();
        assert_eq!(decompress(&file).unwrap(), all);
        assert!(decompress(b"taarH").is_err());
        assert!(decompress(b"taarA\x00\x05\x41").is_err());
    }

    #[test]
    fn the_model_finds_the_stretch() {
        let m = Counted::new(&[3, 0, 5]).unwrap();
        assert_eq!(m.stretch(0), (0, 3));
        assert_eq!(m.stretch(1), (3, 3)); // never seen: no stretch
        assert_eq!((m.find(2), m.find(3), m.find(7)), (0, 2, 2));
        assert!(Counted::new(&[0, 0]).is_err());
    }
}
