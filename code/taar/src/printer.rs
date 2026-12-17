//! Short programs that print long texts (chapter 17). Each function below
//! is a few lines of Rust and prints a text far longer than itself: a
//! season of IPL tosses, the digits of π, and bytes from a seed. taar
//! reports each function's own length beside the text it printed, so the
//! two can be compared with what the compressors make of the text.
//!
//!   taar print --tosses N [--seed S] OUT   N lines "TOSS WON BY HOME" or
//!                                          "AWAY", one seeded toss each
//!   taar print --pi N OUT                  the first N digits of π
//!   taar print --noise N [--seed S] OUT    N seeded bytes

use crate::net::{SEED, Seeded};

/// This file, so that each printer can report its own length.
const SOURCE: &str = include_str!("printer.rs");

// --- the printers: each ends with a line holding only "}" ---

pub fn tosses(n: usize, seed: u64) -> Vec<u8> {
    let mut r = Seeded::new(seed);
    let mut out = Vec::new();
    for _ in 0..n {
        let side = if r.draw() >> 63 == 1 { "HOME" } else { "AWAY" };
        out.extend_from_slice(format!("TOSS WON BY {side}\n").as_bytes());
    }
    out
}

pub fn noise(n: usize, seed: u64) -> Vec<u8> {
    let mut r = Seeded::new(seed);
    (0..n).map(|_| (r.draw() >> 56) as u8).collect()
}

/// Rabinowitz and Wagon's spigot (1995), four digits at a time: π as a
/// sum of fractions, carried from the last term back to the first.
pub fn pi(digits: usize) -> Vec<u8> {
    let n = digits.div_ceil(4) * 14;
    let mut f = vec![2000u64; n + 1];
    let (mut c, mut carry, mut out) = (n, 0u64, String::new());
    while c > 0 {
        let (mut d, mut b) = (0u64, c);
        loop {
            d += f[b] * 10_000;
            let g = 2 * b as u64 - 1;
            f[b] = d % g;
            d /= g;
            b -= 1;
            if b == 0 {
                break;
            }
            d *= b as u64;
        }
        out += &format!("{:04}", carry + d / 10_000);
        carry = d % 10_000;
        c -= 14;
    }
    out.truncate(digits);
    out.into_bytes()
}

// --- the end of the printers ---

/// A function's source in this file, from `pub fn NAME(` to the line
/// that holds only "}": its lines and its bytes.
pub fn length(name: &str) -> (usize, usize) {
    let start = SOURCE.find(&format!("pub fn {name}(")).expect("a printer");
    let end = start + SOURCE[start..].find("\n}\n").expect("its end") + 3;
    let body = &SOURCE[start..end];
    (body.lines().count(), body.len())
}

/// `taar print --tosses N [--seed S] OUT`, `--pi N OUT`, `--noise N OUT`.
pub fn main(args: &[String]) -> Result<(), String> {
    let mut a: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut seed = SEED;
    if let Some(i) = a.iter().position(|x| *x == "--seed") {
        let s = a.get(i + 1).ok_or("--seed needs a number")?;
        seed = s.parse().map_err(|_| format!("--seed {s}"))?;
        a.drain(i..i + 2);
    }
    let usage = "usage: taar print --tosses N [--seed S] OUT, taar print \
                 --pi N OUT, or taar print --noise N [--seed S] OUT";
    let [what, n, out] = a[..] else {
        return Err(usage.into());
    };
    let n: usize = n.parse().map_err(|_| format!("{what} {n}"))?;
    let (name, text) = match what {
        "--tosses" => ("tosses", tosses(n, seed)),
        "--noise" => ("noise", noise(n, seed)),
        "--pi" if n <= 100_000 => ("pi", pi(n)),
        "--pi" => return Err("--pi: at most 100000 digits".into()),
        _ => return Err(usage.into()),
    };
    std::fs::write(out, &text).map_err(|e| format!("{out}: {e}"))?;
    let (lines, bytes) = length(name);
    let head = &text[..text.len().min(32)];
    let shown = if name == "noise" {
        let n: Vec<String> = head[..8.min(head.len())]
            .iter()
            .map(|b| b.to_string())
            .collect();
        format!("the bytes {} ...", n.join(" "))
    } else {
        String::from_utf8_lossy(head).replace('\n', "|") + " ..."
    };
    println!("wrote: {out}, {} bytes, starting {shown}", text.len());
    println!(
        "the program: fn {name} in taar/src/printer.rs, {lines} lines, \
         {bytes} bytes of Rust{}",
        if name == "pi" {
            String::new()
        } else {
            format!(", seed {seed}")
        }
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pi_starts_right() {
        assert_eq!(pi(30), b"314159265358979323846264338327");
    }

    #[test]
    fn pi_digits_do_not_depend_on_how_many() {
        let long = pi(2000);
        assert_eq!(&long[..1000], &pi(1000)[..]);
    }

    #[test]
    fn each_toss_line_is_17_bytes() {
        let t = tosses(100, SEED);
        assert_eq!(t.len(), 1700);
        let home = t.split(|&b| b == b'\n').filter(|l| l.ends_with(b"HOME"));
        let h = home.count();
        assert!((30..70).contains(&h), "{h} of 100");
    }

    #[test]
    fn the_printers_are_short() {
        for name in ["tosses", "noise", "pi"] {
            let (lines, bytes) = length(name);
            assert!(lines < 30 && bytes < 1000, "{name}: {lines}, {bytes}");
        }
    }
}
