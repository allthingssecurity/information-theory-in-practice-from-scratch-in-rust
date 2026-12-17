//! KL everywhere (chapter 13): two networks' chances for the same bytes,
//! compared byte by byte, as chapter 7 compared two books. The same few
//! lines judge a student against its teacher (`distil`), a tuned network
//! against the one it started from (`tune`), and any changed copy of a
//! network against the original.
//!
//!   taar kl [--whole] FIRST.net SECOND.net TEXT
//!        on TEXT's held-out last 10% (or, with --whole, on all of it): each
//!        network's bits a byte, the KL divergence both ways, and how often
//!        their first guesses agree

use std::path::Path;

use crate::data::split_point;
use crate::net::{self, BYTES, Net, Recipe, Rule, SHARDS, Seeded, shares};

/// The KL divergence of `p` from `q`, in bits: each choice's extra,
/// log₂(p / q), weighed by p's own share and added (chapter 7). A choice
/// with no share in p adds nothing, however q prices it.
pub fn kl_bits(p: &[f32], q: &[f32]) -> f64 {
    let mut sum = 0.0;
    for (&p, &q) in p.iter().zip(q) {
        if p > 0.0 {
            let (p, q) = (p as f64, q as f64);
            sum += p * (p / q).log2();
        }
    }
    sum
}

/// One held-out byte, by two networks.
#[derive(Clone, Copy)]
pub struct Byte {
    /// Its surprise by the first network's chances, and by the second's.
    pub bits: [f64; 2],
    /// KL(first ‖ second) and KL(second ‖ first) at this byte, in bits.
    pub kl: [f64; 2],
    /// Did both networks give their biggest share to the same byte?
    pub same: bool,
}

/// Both networks' shares for the bytes at `at`, compared. The positions
/// are cut into SHARDS fixed parts, so the result is the same whatever the
/// number of threads.
pub fn compare(
    a: &Net,
    b: &Net,
    text: &[u8],
    at: &[usize],
    threads: usize,
) -> Vec<Byte> {
    let part = at.len().div_ceil(SHARDS).max(1);
    let parts: Vec<&[usize]> = at.chunks(part).collect();
    let done = net::on_threads(parts.len(), threads, |s| {
        let mut out = Vec::with_capacity(parts[s].len());
        for c in parts[s].chunks(BYTES) {
            let mut sa = a.scores_at(text, c);
            let mut sb = b.scores_at(text, c);
            let rows = sa
                .as_chunks_mut::<BYTES>()
                .0
                .iter_mut()
                .zip(sb.as_chunks_mut::<BYTES>().0.iter_mut());
            for ((p, q), &i) in rows.zip(c) {
                shares(p);
                shares(q);
                let came = text[i] as usize;
                out.push(Byte {
                    bits: [
                        (1.0 / p[came] as f64).log2(),
                        (1.0 / q[came] as f64).log2(),
                    ],
                    kl: [kl_bits(p, q), kl_bits(q, p)],
                    same: first_guess(p) == first_guess(q),
                });
            }
        }
        out
    });
    done.into_iter().flatten().collect()
}

/// The byte with the biggest share (the first of them, on a tie).
pub fn first_guess(p: &[f32]) -> usize {
    let mut best = 0;
    for (b, &v) in p.iter().enumerate() {
        if v > p[best] {
            best = b;
        }
    }
    best
}

/// The averages over the bytes: bits a byte by each network, KL both ways
/// (bits a byte), and the share of bytes with the same first guess.
pub struct Sums {
    pub bits: [f64; 2],
    pub kl: [f64; 2],
    pub same: f64,
}

pub fn sums(bytes: &[Byte]) -> Sums {
    let n = bytes.len().max(1) as f64;
    let mut s = Sums {
        bits: [0.0; 2],
        kl: [0.0; 2],
        same: 0.0,
    };
    for b in bytes {
        for j in 0..2 {
            s.bits[j] += b.bits[j];
            s.kl[j] += b.kl[j];
        }
        s.same += b.same as u8 as f64;
    }
    for j in 0..2 {
        s.bits[j] /= n;
        s.kl[j] /= n;
    }
    s.same /= n;
    s
}

/// Train `net` for `recipe.steps` steps, each step judged by `rule`, on
/// positions picked from `text[..train]` exactly as chapter 9's `train`
/// picks them (the same seed gives the same positions in the same order).
/// The learning rate falls in a straight line to 0. `report` sees the
/// network at step 0, at 10 evenly spaced steps and at the last.
pub fn train_by(
    net: &mut Net,
    text: &[u8],
    train: usize,
    recipe: Recipe,
    threads: usize,
    rule: &Rule,
    mut report: impl FnMut(usize, &Net),
) {
    let k = net.known;
    let mut pick = Seeded::new(recipe.seed ^ 0x7461_6172); // "taar"
    let every = (recipe.steps / 10).max(1);
    for s in 0..=recipe.steps {
        if s % every == 0 || s == recipe.steps {
            report(s, net);
        }
        if s == recipe.steps {
            break;
        }
        let at: Vec<usize> = (0..recipe.batch)
            .map(|_| k + pick.below(train - k))
            .collect();
        let left = (recipe.steps - s) as f32 / recipe.steps as f32;
        net::step_by(net, text, &at, recipe.rate * left, threads, rule);
    }
}

pub fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

pub fn name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map_or(path.to_string(), |n| n.to_string_lossy().into_owned())
}

pub fn load(path: &str) -> Result<Net, String> {
    let (n, _, _) =
        net::load(&read(path)?).map_err(|e| format!("{path}: {e}"))?;
    Ok(n)
}

pub fn threads() -> usize {
    std::env::var("THREADS")
        .ok()
        .and_then(|t| t.parse().ok())
        .unwrap_or(4)
        .clamp(1, 4)
}

/// The held-out positions of a text (its last 10%), each with at least
/// `known` bytes before it.
pub fn held_out(text: &[u8], known: usize) -> Vec<usize> {
    (split_point(text).max(known)..text.len()).collect()
}

/// `taar kl [--whole] FIRST SECOND TEXT`.
pub fn main(args: &[String]) -> Result<(), String> {
    let mut args: Vec<&str> = args.iter().map(String::as_str).collect();
    let whole = args
        .iter()
        .position(|a| *a == "--whole")
        .map(|i| args.remove(i));
    let [fa, fb, path] = args[..] else {
        return Err("usage: taar kl [--whole] FIRST.net SECOND.net TEXT".into());
    };
    let (a, b) = (load(fa)?, load(fb)?);
    let text = read(path)?;
    let k = a.known.max(b.known);
    let at: Vec<usize> = match whole {
        Some(_) => (k..text.len()).collect(),
        None => held_out(&text, k),
    };
    if at.is_empty() {
        return Err(format!("{path}: too short"));
    }
    let bytes = compare(&a, &b, &text, &at, threads());
    let s = sums(&bytes);
    let (na, nb) = (name(fa), name(fb));
    match whole {
        Some(_) => println!(
            "text: {path}, all of it after the first {k} bytes: {} bytes",
            at.len()
        ),
        None => println!(
            "text: {path} (its last 10%, the held-out text), {} bytes",
            at.len()
        ),
    }
    println!("first: {na}, {} parameters", a.size());
    println!("second: {nb}, {} parameters", b.size());
    println!(
        "bits a byte on the text: first {:.3}, second {:.3}",
        s.bits[0], s.bits[1]
    );
    let ln2 = std::f64::consts::LN_2;
    println!(
        "KL(first ‖ second): {:.4} bits a byte, {:.4} nats (weighed by the \
         first's chances)",
        s.kl[0],
        s.kl[0] * ln2
    );
    println!(
        "KL(second ‖ first): {:.4} bits a byte, {:.4} nats (weighed by the \
         second's chances)",
        s.kl[1],
        s.kl[1] * ln2
    );
    let mut sorted: Vec<f64> = bytes.iter().map(|b| b.kl[0]).collect();
    sorted.sort_by(f64::total_cmp);
    let (imax, max) =
        bytes.iter().enumerate().fold((0, f64::MIN), |m, (i, b)| {
            if b.kl[0] > m.1 { (i, b.kl[0]) } else { m }
        });
    println!(
        "KL(first ‖ second), byte by byte: half the bytes below {:.4}; 99% \
         below {:.4}; the largest {:.3} bits, at byte {} of them ({})",
        sorted[sorted.len() / 2],
        sorted[sorted.len() * 99 / 100],
        max,
        imax + 1,
        shown(text[at[imax]])
    );
    println!("the same first guess: {:.1}% of the bytes", 100.0 * s.same);
    println!(
        "Mitali's slip: {:.4} bits a byte (KL({na} ‖ {nb})), {} {}, {} \
         bytes; {:.3} and {:.3} bits a byte on the text",
        s.kl[0],
        name(path),
        if whole.is_some() { "whole" } else { "held-out" },
        at.len(),
        s.bits[0],
        s.bits[1]
    );
    Ok(())
}

pub fn shown(b: u8) -> String {
    match b {
        b' ' => "space".to_string(),
        b'\n' => "\\n".to_string(),
        33..=126 => (b as char).to_string(),
        _ => format!("{b}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kl_by_hand() {
        // p = (1/2, 1/4, 1/4), q = (1/4, 1/4, 1/2): 1/2 × 1 + 0 - 1/4 × 1
        let p = [0.5, 0.25, 0.25];
        let q = [0.25, 0.25, 0.5];
        assert!((kl_bits(&p, &q) - 0.25).abs() < 1e-9);
        // the other way: 1/4 × -1 + 0 + 1/2 × 1
        assert!((kl_bits(&q, &p) - 0.25).abs() < 1e-9);
        assert_eq!(kl_bits(&p, &p), 0.0);
        let r = [0.5, 0.5, 0.0];
        // 1/2 × log2(2) + 1/2 × log2(2) + 0: a 0 share adds nothing
        assert!((kl_bits(&r, &q) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn same_net_no_kl_and_threads_agree() {
        let text: Vec<u8> = b"the cat sat on the mat. ".repeat(40);
        let a = Net::new(4, 8, 16, 1);
        let b = Net::new(4, 8, 16, 2);
        let at: Vec<usize> = (4..text.len()).collect();
        let same = sums(&compare(&a, &a, &text, &at, 4));
        assert!(same.kl[0].abs() < 1e-6 && same.kl[1].abs() < 1e-6);
        assert_eq!(same.same, 1.0);
        let one = sums(&compare(&a, &b, &text, &at, 1));
        let four = sums(&compare(&a, &b, &text, &at, 4));
        assert_eq!(one.kl, four.kl);
        assert!(one.kl[0] > 0.0 && one.kl[1] > 0.0);
    }

    #[test]
    fn train_by_came_is_chapter_9s_training() {
        let text: Vec<u8> = b"abcabcabd abcabcabd ".repeat(30);
        let r = Recipe {
            steps: 20,
            batch: 16,
            rate: 0.5,
            seed: 7,
        };
        let mut a = Net::new(4, 8, 16, 7);
        let mut b = Net::new(4, 8, 16, 7);
        let train = text.len() * 9 / 10;
        let rule = |at: &[usize], d: &mut [f32]| net::came(&text, at, d);
        train_by(&mut a, &text, train, r, 2, &rule, |_, _| {});
        let held: Vec<usize> = (train..text.len()).collect();
        net::train(&mut b, &text, train, &held, r, 2, |_| {});
        assert_eq!(a.p, b.p);
    }
}
