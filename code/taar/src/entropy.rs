//! Average surprise (chapter 2): one number for a whole text. Each
//! symbol's surprise from chapter 1, weighted by its share and added up:
//! the entropy of the text's symbols, each counted on its own (order-0).
//!
//!   taar entropy FILE              each byte of FILE counted on its own
//!   taar entropy --capitals FILE   a and A as one, as chapter 1 counted
//!   taar entropy --chars FILE      each character, as UTF-8 stores it
//!   taar entropy --lines FILE      each different line is one message
//!   taar entropy [...] TEXT MSG    then MSG's bits by TEXT's chances
//!   taar entropy --order K ...     with K letters known (chapter 3)

use std::collections::BTreeMap;
use std::path::Path;

use crate::surprise::surprise;

/// What counts as one symbol of a text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unit {
    /// one byte, as the file stores it
    Byte,
    /// one byte, with a and A counted as one (chapter 1's meter)
    Capital,
    /// one character: one byte for English, three for Devanagari
    Char,
    /// one line: a message on Gopal dadu's spike
    Line,
}

impl Unit {
    /// The name of one symbol, and of many.
    fn names(self) -> (&'static str, &'static str) {
        match self {
            Unit::Byte | Unit::Capital => ("byte", "bytes"),
            Unit::Char => ("character", "characters"),
            Unit::Line => ("message", "messages"),
        }
    }
}

/// The entropy of a list of counts, in bits: each surprise, log₂(total /
/// seen), weighted by its share, seen / total, and the weighted surprises
/// added. A count of 0 adds nothing: its share is 0, so it is never paid.
pub fn entropy(counts: &[u64]) -> f64 {
    let total: u64 = counts.iter().sum();
    let mut h = 0.0;
    for &seen in counts {
        if let Some(s) = surprise(seen, total) {
            h += seen as f64 / total as f64 * s;
        }
    }
    h
}

/// The characters of a UTF-8 text, each as the bytes that store it. A byte
/// from 128 to 191 never starts a character: it continues the one before
/// (RFC 3629, section 3). Every other byte starts a new one.
pub fn chars(text: &[u8]) -> Result<Vec<&[u8]>, String> {
    std::str::from_utf8(text).map_err(|e| format!("not UTF-8 text: {e}"))?;
    let mut out = Vec::new();
    let mut start = 0;
    for i in 1..=text.len() {
        if i == text.len() || !(128..=191).contains(&text[i]) {
            out.push(&text[start..i]);
            start = i;
        }
    }
    Ok(out)
}

/// The text cut into symbols by `unit`, each symbol as its bytes.
pub fn symbols(text: &[u8], unit: Unit) -> Result<Vec<Vec<u8>>, String> {
    Ok(match unit {
        Unit::Byte => text.iter().map(|&b| vec![b]).collect(),
        Unit::Capital => {
            text.iter().map(|b| vec![b.to_ascii_uppercase()]).collect()
        }
        Unit::Char => chars(text)?.into_iter().map(<[u8]>::to_vec).collect(),
        Unit::Line => std::str::from_utf8(text)
            .map_err(|e| format!("not UTF-8 text: {e}"))?
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| l.as_bytes().to_vec())
            .collect(),
    })
}

/// Each different symbol and how many times it was seen, the most seen
/// first; symbols seen equally often stay in byte order (a stable sort).
pub fn count(text: &[u8], unit: Unit) -> Result<Vec<(Vec<u8>, u64)>, String> {
    let mut seen: BTreeMap<Vec<u8>, u64> = BTreeMap::new();
    for s in symbols(text, unit)? {
        *seen.entry(s).or_insert(0) += 1;
    }
    let mut v: Vec<(Vec<u8>, u64)> = seen.into_iter().collect();
    v.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    Ok(v)
}

/// A symbol as the table prints it: the space and the line end by name, a
/// byte that is not a printable letter by its number.
fn show(sym: &[u8], unit: Unit) -> String {
    match (sym, unit) {
        (_, Unit::Line) => String::from_utf8_lossy(sym).into_owned(),
        ([b' '], _) => "space".to_string(),
        ([b'\n'], _) => "newline".to_string(),
        ([b @ b'!'..=b'~'], _) => (*b as char).to_string(),
        ([b], Unit::Byte | Unit::Capital) => format!("byte {b}"),
        (_, _) => match std::str::from_utf8(sym) {
            Ok(s) if !s.chars().any(char::is_control) => s.to_string(),
            _ => "(not printable)".to_string(),
        },
    }
}

fn numbers(sym: &[u8]) -> String {
    let n: Vec<String> = sym.iter().map(u8::to_string).collect();
    n.join(" ")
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

/// `taar entropy [--capitals|--chars|--lines] TEXT [MESSAGE]`
fn run(unit: Unit, path: &str, message: Option<&str>) -> Result<(), String> {
    let text = read(path)?;
    let counts = count(&text, unit).map_err(|e| format!("{path}: {e}"))?;
    let total: u64 = counts.iter().map(|(_, n)| n).sum();
    if total == 0 {
        return Err(format!("{path}: nothing to count"));
    }
    let (one, many) = unit.names();
    let kinds = counts.len();
    match unit {
        Unit::Byte => {
            println!("counted: {path}, {total} bytes, {kinds} different")
        }
        Unit::Capital => println!(
            "counted: {path}, {total} bytes (a and A as one), {kinds} \
             different"
        ),
        Unit::Char => println!(
            "counted: {path}, {total} characters in {} bytes ({:.3} bytes \
             a character), {kinds} different",
            text.len(),
            text.len() as f64 / total as f64
        ),
        Unit::Line => {
            println!("counted: {path}, {total} messages, {kinds} different")
        }
    }
    let utf8 = if unit == Unit::Char {
        "  UTF-8 bytes"
    } else {
        ""
    };
    let what = if unit == Unit::Line { "message" } else { one };
    println!(
        "   #     seen  share    surprise  share × surprise{utf8}  {what}"
    );
    let mut h = 0.0;
    for (i, (sym, n)) in counts.iter().enumerate() {
        let s = surprise(*n, total).unwrap_or(f64::NAN);
        let share = *n as f64 / total as f64;
        h += share * s;
        let b = if unit == Unit::Char {
            format!("  {:<11}", numbers(sym))
        } else {
            String::new()
        };
        println!(
            "{:>4} {n:>8}  {share:.3}  {s:>6.3} bits  {:>10.3} bits{b}  {}",
            i + 1,
            share * s,
            show(sym, unit)
        );
    }
    println!(
        "average surprise: {h:.3} bits a {one}, the {kinds} rows of share \
         × surprise added"
    );
    println!(
        "equally likely: {kinds} different {many} would be log₂ {kinds} = \
         {:.3} bits a {one}",
        (kinds as f64).log2()
    );
    let order0 = if unit == Unit::Line { "" } else { "order-0 " };
    print!(
        "Mitali's slip: {h:.3} bits a {one} ({order0}entropy), {}, ",
        name(path)
    );
    if unit == Unit::Char {
        let per_byte = h * total as f64 / text.len() as f64;
        println!(
            "{total} characters in {} bytes ({per_byte:.3} bits a byte)",
            text.len()
        );
    } else {
        println!("{total} {many}");
    }
    if let Some(m) = message {
        bits_of(unit, &counts, total, m)?;
    }
    Ok(())
}

/// The bits of each symbol of a message, by the counted chances, added.
fn bits_of(
    unit: Unit,
    counts: &[(Vec<u8>, u64)],
    total: u64,
    path: &str,
) -> Result<(), String> {
    let mut msg = read(path)?;
    // an editor ends a file with a newline: it is not part of the message
    while msg.last().is_some_and(|b| *b == b'\n' || *b == b'\r') {
        msg.pop();
    }
    let seen: BTreeMap<&[u8], u64> =
        counts.iter().map(|(s, n)| (s.as_slice(), *n)).collect();
    let syms = symbols(&msg, unit).map_err(|e| format!("{path}: {e}"))?;
    let (mut bits, mut never) = (0.0, 0);
    for s in &syms {
        match surprise(seen.get(s.as_slice()).copied().unwrap_or(0), total) {
            Some(b) => bits += b,
            None => never += 1,
        }
    }
    let label = match Path::new(path).file_stem() {
        Some(s) if s == "telegram" => "The telegram",
        _ => "The message",
    };
    let (one, many) = unit.names();
    let size = match unit {
        Unit::Char => {
            format!("{} characters ({} bytes)", syms.len(), msg.len())
        }
        _ => format!("{} {many}", syms.len()),
    };
    if never > 0 {
        println!(
            "{label}: {size}, no finite number of bits: {never} never seen"
        );
    } else if syms.is_empty() {
        println!("{label}: empty, 0 bits");
    } else {
        let avg = bits / syms.len() as f64;
        println!(
            "{label}: {size}, {bits:.3} bits by these chances ({avg:.3} \
             bits a {one})"
        );
    }
    Ok(())
}

/// `taar entropy ...`
pub fn main(args: &[String]) -> Result<(), String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    // chapter 3: the average surprise with the letters before known
    if a.contains(&"--order") {
        return crate::context::orders(&a);
    }
    let (unit, rest) = match a.as_slice() {
        ["--capitals", rest @ ..] => (Unit::Capital, rest),
        ["--chars", rest @ ..] => (Unit::Char, rest),
        ["--lines", rest @ ..] => (Unit::Line, rest),
        rest => (Unit::Byte, rest),
    };
    match rest {
        [text] if !text.starts_with("--") => run(unit, text, None),
        [text, msg] if !text.starts_with("--") => run(unit, text, Some(msg)),
        _ => Err("usage: taar entropy [--capitals | --chars | --lines] \
                  TEXT [MESSAGE] (- reads the keyboard or a pipe)"
            .to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.0005
    }

    #[test]
    fn the_spike_of_twenty() {
        // 12, 4, 2, 1 and 1 forms of 20: 1.671 bits a form
        assert!(close(entropy(&[12, 4, 2, 1, 1]), 1.671));
    }

    #[test]
    fn halving_shares_need_no_calculator() {
        // 8, 4, 2, 1 and 1 of 16: 1/2 × 1 + 1/4 × 2 + 1/8 × 3 + 2/16 × 4
        assert!(close(entropy(&[8, 4, 2, 1, 1]), 1.875));
    }

    #[test]
    fn extremes() {
        assert!(close(entropy(&[20]), 0.0)); // certain: nothing to tell
        assert!(close(entropy(&[20, 0]), 0.0)); // never seen: never paid
        assert!(close(entropy(&[1, 1]), 1.0)); // the IPL toss
        assert!(close(entropy(&[3, 1]), 0.811)); // 3 of 4 and 1 of 4
        assert!(close(entropy(&[4, 4, 4, 4, 4]), 5f64.log2()));
    }

    #[test]
    fn the_even_spread_costs_most() {
        let even = entropy(&[4, 4, 4, 4, 4]);
        for c in [[12, 4, 2, 1, 1], [5, 4, 4, 4, 3], [16, 1, 1, 1, 1]] {
            assert!(entropy(&c) < even);
        }
    }

    #[test]
    fn taar_in_devanagari_is_three_characters_in_nine_bytes() {
        let t = chars("तार".as_bytes()).unwrap();
        assert_eq!(t.len(), 3);
        assert_eq!(t[0], [224, 164, 164]); // त
        assert_eq!(t[1], [224, 164, 190]); // the vowel sign ा
        assert_eq!(t[2], [224, 164, 176]); // र
        assert_eq!(chars(b"TAAR").unwrap().len(), 4);
        assert!(chars(&[224, 164]).is_err()); // a character cut short
    }

    #[test]
    fn units_cut_the_same_text_differently() {
        let t = "Taar तार\n".as_bytes();
        assert_eq!(symbols(t, Unit::Byte).unwrap().len(), 15);
        assert_eq!(symbols(t, Unit::Char).unwrap().len(), 9);
        let caps = count(b"Dada", Unit::Capital).unwrap();
        assert_eq!(caps, vec![(b"A".to_vec(), 2), (b"D".to_vec(), 2)]);
        let lines = count(b"A B\nSEND\nA B\n", Unit::Line).unwrap();
        assert_eq!(lines[0], (b"A B".to_vec(), 2));
    }
}
