//! A code you cannot misread (chapter 4): Huffman's code, built from a
//! text's counts, and a file written with it and read back exactly.
//!
//!   taar huff [--capitals | --chars | --lines] TEXT [MESSAGE]
//!                                   the code table, then MESSAGE coded
//!   taar huff --encode FILE OUT     FILE written with its own code
//!   taar huff --decode IN OUT       read back
//!   taar huff --rank TEXT           Rohan's code: the shortest codewords
//!                                   by rank, and what it reads back
//!   taar huff --order K TEXT        one code for each row of chapter 3's
//!                                   table, against the row's entropy

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap};
use std::path::Path;

use crate::context;
use crate::entropy::{self, Unit};
use crate::surprise::surprise;

/// The longest codeword taar writes. A codeword is kept in a u64; a text
/// needs more than 10^13 bytes before Huffman's tree gets this deep.
pub const MAX_LEN: u32 = 64;

/// Huffman 1952: the code lengths for these counts, one per symbol (0 for
/// a symbol never seen). Put every symbol on the table as a pile; join the
/// two smallest piles into one, again and again, until one pile is left.
/// Each join puts one more binary digit in front of every symbol in it.
/// Ties go to the pile made first, so every machine builds the same code.
pub fn code_lengths(counts: &[u64]) -> Vec<u32> {
    let mut len = vec![0u32; counts.len()];
    // (count, the order the pile was made, the symbols in it), smallest
    // count on top
    let mut piles = BinaryHeap::new();
    for (sym, &n) in counts.iter().enumerate() {
        if n > 0 {
            piles.push(Reverse((n, sym, vec![sym])));
        }
    }
    if piles.len() == 1 {
        // one symbol: it still needs one digit to be written at all
        let Some(Reverse((_, _, only))) = piles.pop() else {
            unreachable!()
        };
        len[only[0]] = 1;
        return len;
    }
    let mut made = counts.len();
    while let (Some(Reverse((a, _, sa))), Some(Reverse((b, _, sb)))) =
        (piles.pop(), piles.pop())
    {
        for &sym in sa.iter().chain(&sb) {
            len[sym] += 1;
        }
        piles.push(Reverse((a + b, made, [sa, sb].concat())));
        made += 1;
    }
    len
}

/// The codewords for these lengths (each as a number, its digits the low
/// `len` binary digits): the shortest first, symbols of one length in
/// order, each codeword one more than the last, with a 0 added on the
/// right when the length grows. Lengths alone fix the code, so a file
/// stores only the lengths (as gzip's format does, RFC 1951, 3.2.2).
pub fn codewords(len: &[u32]) -> Vec<u64> {
    let mut order: Vec<usize> =
        (0..len.len()).filter(|&s| len[s] > 0).collect();
    order.sort_by_key(|&s| (len[s], s));
    let mut code = vec![0u64; len.len()];
    let (mut next, mut at) = (0u64, 0u32);
    for s in order {
        next <<= len[s] - at;
        at = len[s];
        code[s] = next;
        next += 1;
    }
    code
}

/// Kraft's sum: 1/2 to the power of each codeword's length, added. A
/// prefix code's sum is at most 1, and Huffman's is exactly 1.
pub fn kraft(len: &[u32]) -> f64 {
    len.iter()
        .filter(|&&l| l > 0)
        .map(|&l| 0.5f64.powi(l as i32))
        .sum()
}

/// Kraft's sum checked in whole numbers: is it at most 1?
fn kraft_ok(len: &[u32]) -> bool {
    let max = len.iter().copied().max().unwrap_or(0);
    let room = 1u128 << max;
    let used: u128 = len
        .iter()
        .filter(|&&l| l > 0)
        .map(|&l| 1u128 << (max - l))
        .sum();
    used <= room
}

/// Rohan's code: the commonest symbol gets 0, the next 1, then 00, 01, 10,
/// 11, 000, ...: the shortest strings of digits, handed out by rank. The
/// lengths and codewords, one per symbol.
pub fn by_rank(counts: &[u64]) -> (Vec<u32>, Vec<u64>) {
    let mut ranked: Vec<usize> =
        (0..counts.len()).filter(|&s| counts[s] > 0).collect();
    ranked.sort_by_key(|&s| (Reverse(counts[s]), s));
    let (mut len, mut code) =
        (vec![0u32; counts.len()], vec![0u64; counts.len()]);
    for (r, s) in ranked.into_iter().enumerate() {
        // rank r: write r + 2 in binary and drop its leading 1
        let n = r as u64 + 2;
        len[s] = 63 - n.leading_zeros();
        code[s] = n - (1 << len[s]);
    }
    (len, code)
}

/// Binary digits, packed eight to a byte, the first digit in the highest
/// place of the first byte.
#[derive(Default)]
pub struct Digits {
    pub bytes: Vec<u8>,
    pub count: u64,
}

impl Digits {
    /// Write the low `len` digits of `code`, the highest first.
    pub fn push(&mut self, code: u64, len: u32) {
        for i in (0..len).rev() {
            if self.count.is_multiple_of(8) {
                self.bytes.push(0);
            }
            if code >> i & 1 == 1 {
                let last = self.bytes.len() - 1;
                self.bytes[last] |= 0x80 >> (self.count % 8);
            }
            self.count += 1;
        }
    }

    /// Digit number `i` (from 0), as 0 or 1.
    pub fn get(&self, i: u64) -> u64 {
        (self.bytes[(i / 8) as usize] >> (7 - i % 8)) as u64 & 1
    }
}

/// The encoder: each byte of the text, replaced by its codeword.
pub fn encode(text: &[u8], len: &[u32], code: &[u64]) -> Digits {
    let mut out = Digits::default();
    for &b in text {
        out.push(code[b as usize], len[b as usize]);
    }
    out
}

/// The decoder: read digits until they spell a codeword, write its byte,
/// start again; stop after `n` bytes. With a prefix code the first
/// codeword spelled is the only one that can start there.
pub fn decode(
    digits: &Digits,
    n: u64,
    len: &[u32],
    code: &[u64],
) -> Result<Vec<u8>, String> {
    let book: HashMap<(u32, u64), u8> = (0..len.len())
        .filter(|&s| len[s] > 0)
        .map(|s| ((len[s], code[s]), s as u8))
        .collect();
    let mut out = Vec::with_capacity(n as usize);
    let (mut word, mut l, mut i) = (0u64, 0u32, 0u64);
    while (out.len() as u64) < n {
        if i == digits.count || l == MAX_LEN {
            return Err("the coded text ends inside a codeword".to_string());
        }
        word = word << 1 | digits.get(i);
        l += 1;
        i += 1;
        if let Some(&b) = book.get(&(l, word)) {
            out.push(b);
            (word, l) = (0, 0);
        }
    }
    Ok(out)
}

/// The file taar writes: "taar" and the letter H, the text's length in
/// bytes (8 bytes), the code table as 256 code lengths (one byte each, 0
/// for a byte never seen), then the coded text.
const MAGIC: &[u8; 5] = b"taarH";
const HEAD: usize = MAGIC.len() + 8 + 256;

/// A text written with its own Huffman code: the whole file, and the
/// coded text's length in binary digits.
pub fn compress(text: &[u8]) -> Result<(Vec<u8>, u64), String> {
    let mut counts = [0u64; 256];
    for &b in text {
        counts[b as usize] += 1;
    }
    let len = code_lengths(&counts);
    if len.iter().any(|&l| l > MAX_LEN) {
        return Err("the code got longer than 64 binary digits".to_string());
    }
    let digits = encode(text, &len, &codewords(&len));
    let mut file = Vec::with_capacity(HEAD + digits.bytes.len());
    file.extend_from_slice(MAGIC);
    file.extend_from_slice(&(text.len() as u64).to_be_bytes());
    file.extend(len.iter().map(|&l| l as u8));
    file.extend_from_slice(&digits.bytes);
    Ok((file, digits.count))
}

/// Read a file `compress` wrote and give back the text.
pub fn decompress(file: &[u8]) -> Result<Vec<u8>, String> {
    if file.len() < HEAD || &file[..MAGIC.len()] != MAGIC {
        return Err("not a file taar huff --encode wrote".to_string());
    }
    let mut n = [0u8; 8];
    n.copy_from_slice(&file[MAGIC.len()..MAGIC.len() + 8]);
    let n = u64::from_be_bytes(n);
    let len: Vec<u32> = file[MAGIC.len() + 8..HEAD]
        .iter()
        .map(|&l| l as u32)
        .collect();
    if len.iter().any(|&l| l > MAX_LEN) || !kraft_ok(&len) {
        return Err("its code table is not a prefix code".to_string());
    }
    let body = &file[HEAD..];
    let digits = Digits {
        bytes: body.to_vec(),
        count: body.len() as u64 * 8,
    };
    decode(&digits, n, &len, &codewords(&len))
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

/// A codeword as its digits.
pub fn spell(code: u64, len: u32) -> String {
    (0..len)
        .rev()
        .map(|i| if code >> i & 1 == 1 { '1' } else { '0' })
        .collect()
}

/// A symbol as the tables print it, as chapter 2's tables do.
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

/// A text as one line: a line end as \n, a byte that is not a printable
/// letter as a dot.
fn one_line(text: &[u8]) -> String {
    text.iter()
        .map(|&b| match b {
            b'\n' => "\\n".to_string(),
            b' '..=b'~' => (b as char).to_string(),
            _ => ".".to_string(),
        })
        .collect()
}

/// The symbols of a text in a fixed order (by their bytes) with their
/// counts: the order Huffman's ties are broken in.
fn table(text: &[u8], unit: Unit) -> Result<(Vec<Vec<u8>>, Vec<u64>), String> {
    let mut seen: BTreeMap<Vec<u8>, u64> = BTreeMap::new();
    for s in entropy::symbols(text, unit)? {
        *seen.entry(s).or_insert(0) += 1;
    }
    Ok(seen.into_iter().unzip())
}

/// `taar huff [--capitals | --chars | --lines] TEXT [MESSAGE]`
fn code_table(
    unit: Unit,
    path: &str,
    message: Option<&str>,
) -> Result<(), String> {
    let text = read(path)?;
    let (syms, counts) =
        table(&text, unit).map_err(|e| format!("{path}: {e}"))?;
    let total: u64 = counts.iter().sum();
    if total == 0 {
        return Err(format!("{path}: nothing to count"));
    }
    let len = code_lengths(&counts);
    let code = codewords(&len);
    let (one, many) = match unit {
        Unit::Byte | Unit::Capital => ("byte", "bytes"),
        Unit::Char => ("character", "characters"),
        Unit::Line => ("message", "messages"),
    };
    let caps = if unit == Unit::Capital {
        " (a and A as one)"
    } else {
        ""
    };
    let kinds = syms.len();
    match unit {
        Unit::Char => println!(
            "counted: {path}, {total} characters in {} bytes, {kinds} different",
            text.len()
        ),
        _ => {
            println!("counted: {path}, {total} {many}{caps}, {kinds} different")
        }
    }
    let width = len.iter().copied().max().unwrap_or(1).max(8) as usize;
    println!(
        "   #     seen  surprise     digits  {:<width$}  {one}",
        "codeword"
    );
    let mut rows: Vec<usize> = (0..kinds).collect();
    rows.sort_by_key(|&s| (Reverse(counts[s]), len[s], s));
    let (mut h, mut digits) = (0.0, 0u64);
    for (i, &s) in rows.iter().enumerate() {
        let bits = surprise(counts[s], total).unwrap_or(f64::NAN);
        h += counts[s] as f64 / total as f64 * bits;
        digits += counts[s] * len[s] as u64;
        println!(
            "{:>4} {:>8}  {bits:>6.3} bits {:>8}  {:<width$}  {}",
            i + 1,
            counts[s],
            len[s],
            spell(code[s], len[s]),
            show(&syms[s], unit)
        );
    }
    let avg = digits as f64 / total as f64;
    println!(
        "average code length: {avg:.3} binary digits a {one} (Huffman \
         code), the {kinds} rows of share × digits added"
    );
    println!("average surprise:    {h:.3} bits a {one} (entropy)");
    println!(
        "Kraft's sum: {:.3} ({kinds} codewords: 1/2 to the power of each \
         length, added)",
        kraft(&len)
    );
    let (lo, hi) = (
        len.iter().copied().filter(|&l| l > 0).min().unwrap_or(0),
        len.iter().copied().max().unwrap_or(0),
    );
    println!(
        "Mitali's slip: {avg:.3} bits a {one} (Huffman code, {lo} to {hi} \
         binary digits a codeword), {}, {total} {many}{caps}; {:.3} above \
         the entropy",
        name(path),
        avg - h
    );
    if let Some(m) = message {
        code_message(unit, &syms, &counts, &len, &code, m)?;
    }
    Ok(())
}

/// A message coded letter by letter with a text's code, then read back.
fn code_message(
    unit: Unit,
    syms: &[Vec<u8>],
    counts: &[u64],
    len: &[u32],
    code: &[u64],
    path: &str,
) -> Result<(), String> {
    let mut msg = read(path)?;
    while msg.last().is_some_and(|b| *b == b'\n' || *b == b'\r') {
        msg.pop();
    }
    let total: u64 = counts.iter().sum();
    let index: BTreeMap<&[u8], usize> = syms
        .iter()
        .enumerate()
        .map(|(i, s)| (s.as_slice(), i))
        .collect();
    let shown_path = if path == "-" {
        "the keyboard or a pipe"
    } else {
        path
    };
    println!("message: {shown_path}, {} bytes", msg.len());
    println!("  #  letter      surprise  digits  codeword");
    let (mut wire, mut bits, mut digits) = (String::new(), 0.0, 0u64);
    let parts =
        entropy::symbols(&msg, unit).map_err(|e| format!("{path}: {e}"))?;
    for (i, s) in parts.iter().enumerate() {
        let Some(&k) = index.get(s.as_slice()) else {
            return Err(format!("{path}: letter {} is not in the code", i + 1));
        };
        let b = surprise(counts[k], total).unwrap_or(f64::NAN);
        bits += b;
        digits += len[k] as u64;
        let w = spell(code[k], len[k]);
        println!(
            "{:>3}  {:<8}  {b:>6.3} bits  {:>6}  {w}",
            i + 1,
            show(s, unit),
            len[k]
        );
        wire.push_str(&w);
    }
    // read the digits back with the same code: walk them until each
    // codeword is spelled
    let mut back = Vec::new();
    let mut word = String::new();
    for d in wire.chars() {
        word.push(d);
        if let Some(k) = (0..syms.len())
            .find(|&k| len[k] > 0 && spell(code[k], len[k]) == word)
        {
            back.extend_from_slice(&syms[k]);
            if unit == Unit::Line {
                back.push(b'\n');
            }
            word.clear();
        }
    }
    println!("the wire: {wire}");
    println!("read back: {}", one_line(&back));
    let label = match Path::new(path).file_stem() {
        Some(s) if s == "telegram" => "The telegram",
        _ => "The message",
    };
    println!(
        "{label}: {} bytes, {digits} binary digits by this code ({bits:.3} \
         bits by these chances)",
        msg.len()
    );
    Ok(())
}

/// `taar huff --encode FILE OUT`
fn encode_file(path: &str, out: &str) -> Result<(), String> {
    let text = read(path)?;
    let (file, digits) = compress(&text)?;
    write(out, &file)?;
    let len = &file[MAGIC.len() + 8..HEAD];
    let used: Vec<u8> = len.iter().copied().filter(|&l| l > 0).collect();
    let body = file.len() - HEAD;
    println!(
        "read: {path}, {} bytes, {} different",
        text.len(),
        used.len()
    );
    if let (Some(lo), Some(hi)) = (used.iter().min(), used.iter().max()) {
        println!(
            "code: Huffman, {} codewords, {lo} to {hi} binary digits long",
            used.len()
        );
    }
    println!(
        "coded text: {digits} binary digits in {body} bytes (the last byte \
         padded with {} zeros)",
        body as u64 * 8 - digits
    );
    println!(
        "code table: 256 code lengths, 256 bytes; the name and the length \
         of the text: {} bytes",
        MAGIC.len() + 8
    );
    println!("wrote: {out}, {} bytes", file.len());
    let n = text.len().max(1) as f64;
    println!(
        "Mitali's slip: {:.3} bits a byte (Huffman code, table included), \
         {}, {} bytes; {:.3} without the table",
        file.len() as f64 * 8.0 / n,
        name(path),
        text.len(),
        digits as f64 / n
    );
    Ok(())
}

/// `taar huff --decode IN OUT`
fn decode_file(path: &str, out: &str) -> Result<(), String> {
    let file = read(path)?;
    let text = decompress(&file).map_err(|e| format!("{path}: {e}"))?;
    let used: Vec<u8> = file[MAGIC.len() + 8..HEAD]
        .iter()
        .copied()
        .filter(|&l| l > 0)
        .collect();
    println!(
        "read: {path}, {} bytes: a code table of {} codewords, then {} \
         bytes of coded text",
        file.len(),
        used.len(),
        file.len() - HEAD
    );
    write(out, &text)?;
    println!("wrote: {out}, {} bytes", text.len());
    Ok(())
}

/// `taar huff --rank TEXT`: Rohan's code, its average length and Kraft's
/// sum, and the text read back from its digits.
fn rank(path: &str) -> Result<(), String> {
    let text = read(path)?;
    let mut counts = [0u64; 256];
    for &b in &text {
        counts[b as usize] += 1;
    }
    let total = text.len() as u64;
    if total == 0 {
        return Err(format!("{path}: nothing to count"));
    }
    let (len, code) = by_rank(&counts);
    let mut rows: Vec<usize> = (0..256).filter(|&s| counts[s] > 0).collect();
    rows.sort_by_key(|&s| (Reverse(counts[s]), s));
    println!("counted: {path}, {total} bytes, {} different", rows.len());
    println!("   #     seen  surprise     digits  codeword  byte");
    let (mut h, mut digits) = (0.0, 0u64);
    for (i, &s) in rows.iter().enumerate() {
        let bits = surprise(counts[s], total).unwrap_or(f64::NAN);
        h += counts[s] as f64 / total as f64 * bits;
        digits += counts[s] * len[s] as u64;
        println!(
            "{:>4} {:>8}  {bits:>6.3} bits {:>8}  {:<8}  {}",
            i + 1,
            counts[s],
            len[s],
            spell(code[s], len[s]),
            show(&[s as u8], Unit::Byte)
        );
    }
    let avg = digits as f64 / total as f64;
    println!(
        "average code length: {avg:.3} binary digits a byte (codewords by \
         rank), the {} rows of share × digits added",
        rows.len()
    );
    println!("average surprise:    {h:.3} bits a byte (entropy)");
    println!(
        "Kraft's sum: {:.3} ({} codewords: 1/2 to the power of each \
         length, added)",
        kraft(&len),
        rows.len()
    );
    let wire = encode(&text, &len, &code);
    let back = decode(&wire, total, &len, &code).unwrap_or_default();
    let first = text.iter().zip(&back).position(|(a, b)| a != b);
    let show_n = 40.min(text.len());
    println!("the text:  {}", one_line(&text[..show_n]));
    println!("read back: {}", one_line(&back[..show_n.min(back.len())]));
    match first {
        Some(i) => println!(
            "read back: {} bytes, differs from {} from byte {} on",
            back.len(),
            name(path),
            i + 1
        ),
        None if back.len() as u64 == total => {
            println!(
                "read back: {} bytes, the same as {}",
                back.len(),
                name(path)
            )
        }
        None => {
            println!("read back: the digits ran out after {} bytes", back.len())
        }
    }
    println!(
        "Mitali's slip: {avg:.3} binary digits a byte (codewords by rank, \
         Kraft's sum {:.3}), {}, {total} bytes; read back, {}",
        kraft(&len),
        name(path),
        if first.is_none() && back.len() as u64 == total {
            "the same text"
        } else {
            "a different text"
        }
    );
    Ok(())
}

/// `taar huff --order K TEXT`: one Huffman code for each row of chapter
/// 3's two-way table, against the rows' entropy.
fn orders(k: &str, path: &str) -> Result<(), String> {
    let k = match k.parse::<usize>() {
        Ok(k) if k <= context::MAX_ORDER => k,
        _ => {
            return Err(format!(
                "--order takes a number from 0 to {}",
                context::MAX_ORDER
            ));
        }
    };
    let text = read(path)?;
    if text.len() <= k {
        return Err(format!("{path}: too short for {k} bytes known"));
    }
    println!("counted: {path}, {} bytes", text.len());
    println!(
        "known     rows  entropy           Huffman, a code a row  whole digits waste"
    );
    let mut last = (0.0, 0.0, 0);
    for j in 0..=k {
        let c = context::count(&text, j);
        let total = c.total() as f64;
        let mut digits = 0u64;
        for row in c.rows() {
            let counts: Vec<u64> = row.iter().map(|w| w.1).collect();
            let len = code_lengths(&counts);
            digits += counts
                .iter()
                .zip(&len)
                .map(|(&n, &l)| n * l as u64)
                .sum::<u64>();
        }
        let (h, d) = (c.entropy(), digits as f64 / total);
        println!(
            "{j:>5} {:>8}  {h:.3} bits a byte  {d:.3} digits a byte      {:.3}",
            c.contexts(),
            d - h
        );
        last = (h, d, c.contexts());
    }
    let known = if k == 1 { "byte" } else { "bytes" };
    println!(
        "Mitali's slip: {k} {known} known: {:.3} binary digits a byte with \
         one Huffman code a row, {:.3} above {:.3} bits a byte (order-{k} \
         entropy), {}, {} bytes; the {} code tables not counted",
        last.1,
        last.1 - last.0,
        last.0,
        name(path),
        text.len(),
        last.2
    );
    Ok(())
}

/// `taar huff ...`
pub fn main(args: &[String]) -> Result<(), String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let plain = |s: &str| !s.starts_with("--");
    match a.as_slice() {
        ["--encode", f, out] if plain(f) && plain(out) => encode_file(f, out),
        ["--decode", f, out] if plain(f) && plain(out) => decode_file(f, out),
        ["--rank", f] if plain(f) => rank(f),
        ["--order", k, f] if plain(f) => orders(k, f),
        rest => {
            let (unit, rest) = match rest {
                ["--capitals", rest @ ..] => (Unit::Capital, rest),
                ["--chars", rest @ ..] => (Unit::Char, rest),
                ["--lines", rest @ ..] => (Unit::Line, rest),
                rest => (Unit::Byte, rest),
            };
            match rest {
                [t] if plain(t) => code_table(unit, t, None),
                [t, m] if plain(t) => code_table(unit, t, Some(m)),
                _ => Err("usage: taar huff [--capitals | --chars | --lines] \
                          TEXT [MESSAGE], taar huff --encode FILE OUT, taar \
                          huff --decode IN OUT, taar huff --rank TEXT, or \
                          taar huff --order K TEXT"
                    .to_string()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn average(counts: &[u64]) -> f64 {
        let len = code_lengths(counts);
        let d: u64 = counts.iter().zip(&len).map(|(&n, &l)| n * l as u64).sum();
        d as f64 / counts.iter().sum::<u64>() as f64
    }

    #[test]
    fn the_spike_of_twenty() {
        // 12, 4, 2, 1, 1 forms: join 1 + 1, then 2 + 2, then 4 + 4, then
        // 8 + 12; lengths 1, 2, 3, 4, 4 and 34 digits for 20 forms
        assert_eq!(code_lengths(&[12, 4, 2, 1, 1]), vec![1, 2, 3, 4, 4]);
        assert!((average(&[12, 4, 2, 1, 1]) - 1.7).abs() < 1e-12);
    }

    #[test]
    fn halving_shares_cost_exactly_the_entropy() {
        // the 16 forms: 1/2, 1/4, 1/8, 1/16, 1/16 and 1.875 bits a form
        assert_eq!(code_lengths(&[8, 4, 2, 1, 1]), vec![1, 2, 3, 4, 4]);
        assert!((average(&[8, 4, 2, 1, 1]) - 1.875).abs() < 1e-12);
    }

    #[test]
    fn huffman_fills_the_tree() {
        for c in [vec![12, 4, 2, 1, 1], vec![5, 4, 4, 4, 3], vec![1, 1, 1]] {
            assert_eq!(kraft(&code_lengths(&c)), 1.0);
        }
        // one symbol still gets one digit
        assert_eq!(code_lengths(&[0, 7, 0]), vec![0, 1, 0]);
    }

    #[test]
    fn codewords_are_a_prefix_code() {
        let len = code_lengths(&[12, 4, 2, 1, 1]);
        let code = codewords(&len);
        let w: Vec<String> = (0..5).map(|s| spell(code[s], len[s])).collect();
        assert_eq!(w, ["0", "10", "110", "1110", "1111"]);
        for a in &w {
            for b in &w {
                assert!(a == b || !b.starts_with(a.as_str()));
            }
        }
    }

    #[test]
    fn rohans_code_is_short_and_misread() {
        let mut counts = [0u64; 256];
        for &b in b"ARRIVED SAFELY" {
            counts[b as usize] += 1;
        }
        let (len, code) = by_rank(&counts);
        assert!(kraft(&len) > 1.0);
        let text = b"ARRIVED SAFELY";
        let back = decode(&encode(text, &len, &code), 14, &len, &code).unwrap();
        assert_ne!(back, text);
    }

    #[test]
    fn round_trips() {
        let texts: [&[u8]; 5] = [
            b"",
            b"AAAA",
            b"MANY HAPPY RETURNS OF THE DAY STOP 15 TODAY STOP BLESSINGS DADU",
            "तार taar".as_bytes(),
            &(0..=255u8).cycle().take(5000).collect::<Vec<u8>>(),
        ];
        for t in texts {
            let (file, _) = compress(t).unwrap();
            assert_eq!(decompress(&file).unwrap(), t);
        }
    }

    #[test]
    fn a_broken_file_is_an_error_not_a_panic() {
        let (file, _) = compress(b"ARRIVED SAFELY").unwrap();
        assert!(decompress(&file[..10]).is_err()); // cut short
        assert!(decompress(&file[..HEAD]).is_err()); // no coded text
        let mut bad = file.clone();
        bad[MAGIC.len() + 8 + b'A' as usize] = 1; // A and R both 1 digit...
        bad[MAGIC.len() + 8 + b'R' as usize] = 1;
        bad[MAGIC.len() + 8 + b'E' as usize] = 1; // ...and E: Kraft's sum > 1
        assert!(decompress(&bad).is_err());
        assert!(decompress(b"gzip").is_err());
    }
}
