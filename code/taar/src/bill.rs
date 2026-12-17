//! Akshar Labs' bill, measured end to end (chapter 17): one text through
//! every measure the book built, side by side. For each pair BOOK TEXT,
//! chapter 6's model reads BOOK and stays fixed; it prices TEXT in bits and
//! chapter 5's coder writes TEXT with its chances, read back to check;
//! chapter 16's Hamming(7,4) code protects that file for a noisy wire.
//! Chapter 11's BPE, learned from all the books together, cuts each TEXT
//! into tokens, and a rate in rupees for 1,000 tokens prices them.
//!
//!   taar bill [--rate R] BOOK TEXT [BOOK TEXT ...]

use crate::bpe;
use crate::kl::{name, read};
use crate::model::{Adaptive, ORDER};
use crate::wire::{self, Code};
use crate::xent::{decode_fixed, encode_fixed};

/// Merges, as chapter 11 learned them from both novels.
pub const MERGES: usize = 4000;

/// One text's column of the bill.
pub struct Column {
    pub name: String,
    pub chars: usize,
    pub bytes: usize,
    pub bits: f64,
    pub coded: u64,
    pub protected: u64,
    pub same: bool,
    pub tokens: usize,
}

/// Bytes that hold `digits` binary digits.
pub fn bytes_of(digits: u64) -> u64 {
    digits.div_ceil(8)
}

/// `taar bill [--rate R] BOOK TEXT [BOOK TEXT ...]`.
pub fn main(args: &[String]) -> Result<(), String> {
    let mut a: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut rate = None;
    if let Some(i) = a.iter().position(|x| *x == "--rate") {
        let r = a.get(i + 1).ok_or("--rate needs rupees for 1,000 tokens")?;
        rate = Some(r.parse::<f64>().map_err(|_| format!("--rate {r}"))?);
        a.drain(i..i + 2);
    }
    if a.is_empty() || a.len() % 2 == 1 || a.iter().any(|x| x.starts_with("--"))
    {
        return Err(
            "usage: taar bill [--rate R] BOOK TEXT [BOOK TEXT ...]".into()
        );
    }
    let pairs: Vec<(Vec<u8>, Vec<u8>, &str)> = (a.chunks(2))
        .map(|p| Ok((read(p[0])?, read(p[1])?, p[1])))
        .collect::<Result<_, String>>()?;
    let books: Vec<&[u8]> = pairs.iter().map(|p| p.0.as_slice()).collect();
    let cutter = bpe::learn(&books, MERGES);
    let mut cols = Vec::new();
    for (book, text, path) in &pairs {
        let mut m = Adaptive::new(ORDER);
        m.read(book);
        let cost = encode_fixed(&m, text);
        let back = decode_fixed(&m, &cost.digits, text.len() as u64);
        // chapter 16's code on the coded file's digits, read back too
        let n = cost.digits.count as usize;
        let data = &wire::digits(&cost.digits.bytes)[..n];
        let sent = Code::Hamming.encode(data);
        let (got, _) = Code::Hamming.decode(&sent, n);
        cols.push(Column {
            name: name(path),
            chars: String::from_utf8_lossy(text).chars().count(),
            bytes: text.len(),
            bits: cost.bits,
            coded: cost.digits.count,
            protected: sent.len() as u64,
            same: back == *text && got == data,
            tokens: cutter.cut(text).len(),
        });
    }
    println!(
        "chapter 6's model, {ORDER} bytes known, read each book whole, then \
         fixed; BPE, {} merges learned from {}",
        cutter.vocabulary() - 256,
        (a.chunks(2))
            .map(|p| name(p[0]))
            .collect::<Vec<_>>()
            .join(" and ")
    );
    let row = |label: &str, f: &dyn Fn(&Column) -> String| {
        let cells: String =
            cols.iter().map(|c| format!("{:>17}", f(c))).collect();
        println!("{label:<34}{cells}");
    };
    row("", &|c| c.name.clone());
    row("characters", &|c| c.chars.to_string());
    row("bytes (UTF-8)", &|c| c.bytes.to_string());
    row("bits, by the model", &|c| format!("{:.3}", c.bits));
    row("  bits a byte", &|c| {
        format!("{:.3}", c.bits / c.bytes as f64)
    });
    row("coded by the model (digits)", &|c| c.coded.to_string());
    row("  as a file (bytes)", &|c| bytes_of(c.coded).to_string());
    row("  read back", &|c| {
        if c.same { "the same" } else { "DIFFERENT" }.into()
    });
    row("with Hamming(7,4) (digits)", &|c| c.protected.to_string());
    row("  as a file (bytes)", &|c| {
        bytes_of(c.protected).to_string()
    });
    row("tokens (taar's BPE)", &|c| c.tokens.to_string());
    row("  bits a token", &|c| {
        format!("{:.3}", c.bits / c.tokens as f64)
    });
    if let Some(r) = rate {
        row(&format!("rupees at ₹{r} for 1,000 tokens"), &|c| {
            format!("₹{:.2}", c.tokens as f64 * r / 1000.0)
        });
    }
    let slip: Vec<String> = (cols.iter())
        .map(|c| {
            format!(
                "{}: {} bytes, {:.3} bits, {} bytes coded, {} tokens",
                c.name,
                c.bytes,
                c.bits,
                bytes_of(c.coded),
                c.tokens
            )
        })
        .collect();
    println!("Mitali's slip: {}", slip.join("; "));
    if cols.iter().any(|c| !c.same) {
        return Err("a text did not read back the same".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_fill_whole_bytes() {
        assert_eq!(bytes_of(371), 47);
        assert_eq!(bytes_of(8), 1);
        assert_eq!(bytes_of(9), 2);
    }

    #[test]
    fn hamming_sends_seven_for_four() {
        // chapter 16's telegram: 210 coded digits, 53 blocks, 371 sent
        assert_eq!(Code::Hamming.encode(&[1; 210]).len(), 371);
    }
}
