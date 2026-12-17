//! The KL leash (chapter 13): a network nudged toward a house style by a
//! reward, with a price per byte, β times its KL divergence from the
//! network it started from, so that it cannot wander far.
//!
//!   taar tune --net NET [--beta B] [--words W,W] [--steps N] [--rate R]
//!             [--seed S] [--save OUT] TEXT
//!        a copy of NET tuned on TEXT's first 90%: at each position, a
//!        byte earns 1 if it starts or goes on spelling one of the words
//!        (Keshav's house words, radio and news), and every byte's chances
//!        pay β × log₂(tuned / original). Prints, as it goes, on the
//!        held-out text: the reward a byte, the KL from the original, the
//!        reward less the leash, and the bits a byte of the text itself.
//!
//! Real tuning by preferences scores whole replies with a learned judge
//! and samples them; here the reward is a rule, and every byte's chances
//! are scored exactly, so every number repeats on every machine.

use std::time::Instant;

use crate::data::split_point;
use crate::kl::{self, held_out, kl_bits, name, read};
use crate::net::{self, BYTES, Net, Recipe, SEED, SHARDS, shares};

/// The house words: Keshav's station likes its links to say them.
pub const WORDS: [&str; 2] = ["radio", "news"];

/// The reward for each of the 256 next bytes after `before`: 1 if the
/// letters of the word being written, then this byte, are the start of a
/// house word; 0 otherwise. A word starts after any byte that is not a
/// letter.
pub fn reward(words: &[Vec<u8>], before: &[u8]) -> [f32; BYTES] {
    let start = before
        .iter()
        .rposition(|b| !b.is_ascii_alphabetic())
        .map_or(0, |i| i + 1);
    let part = &before[start..];
    let mut r = [0.0; BYTES];
    for w in words {
        if w.len() > part.len() && w.starts_with(part) {
            r[w[part.len()] as usize] = 1.0;
        }
    }
    r
}

/// log₂ x for a positive x, made of +, × and ÷ only, like chapter 9's `exp`,
/// so that every machine tunes to the same network. x = m × 2^e with m
/// near 1, and ln m = 2 (s + s³/3 + s⁵/5 + ...) with s = (m - 1) / (m + 1).
pub fn log2(x: f64) -> f64 {
    let bits = x.to_bits();
    let mut e = ((bits >> 52) & 0x7ff) as i64 - 1023;
    let mut m = f64::from_bits((bits & ((1 << 52) - 1)) | (1023 << 52));
    if m > std::f64::consts::SQRT_2 {
        m /= 2.0;
        e += 1;
    }
    let s = (m - 1.0) / (m + 1.0);
    let (mut sum, mut term) = (0.0, s);
    for k in 0..12 {
        sum += term / (2 * k + 1) as f64;
        term *= s * s;
    }
    e as f64 + 2.0 * sum * std::f64::consts::LOG2_E
}

/// The tuning cost for one row: with π the tuned shares and ρ the
/// original's, each byte b is worth f(b) = reward(b) - β × log₂(π(b) / ρ(b)),
/// and the row is worth J = the sum of π(b) × f(b): the reward expected,
/// less β times KL(π ‖ ρ). The cost is -J. Each score's slope is
/// -π(b) × (f(b) - J): raise the scores of bytes worth more than the
/// row's average, lower the rest.
pub fn leash_row(pi: &mut [f32], rho: &[f32], r: &[f32], beta: f32) -> f64 {
    shares(pi);
    let f: Vec<f64> = (0..BYTES)
        .map(|b| match pi[b] {
            0.0 => 0.0, // no share: it weighs nothing and has no slope
            p => r[b] as f64 - beta as f64 * log2(p as f64 / rho[b] as f64),
        })
        .collect();
    let j: f64 = (0..BYTES).map(|b| pi[b] as f64 * f[b]).sum();
    for b in 0..BYTES {
        pi[b] = -(pi[b] as f64 * (f[b] - j)) as f32;
    }
    -j
}

/// The best chances for one row, worked out instead of trained: the
/// original's chances, each times 2^(reward / β), shared out again so they
/// add to 1. They earn the most reward less β × KL(π ‖ ρ) a row can.
pub fn best_row(rho: &[f32], r: &[f32], beta: f32) -> Vec<f32> {
    let w: Vec<f64> = (0..BYTES)
        .map(|b| rho[b] as f64 * (r[b] as f64 / beta as f64).exp2())
        .collect();
    let total: f64 = w.iter().sum();
    w.iter().map(|v| (v / total) as f32).collect()
}

/// What the tuned network does on the held-out text, against the
/// original, each an average over the bytes: the reward it expects, KL
/// both ways (bits a byte), and the bits a byte of the text itself.
pub struct Drift {
    pub reward: f64,
    pub kl: f64,
    pub kl_back: f64,
    pub bits: f64,
}

/// With `tuned` None, the best rows (`best_row`) at `beta` stand in for a
/// tuned network.
pub fn drift(
    tuned: Option<&Net>,
    orig: &Net,
    beta: f32,
    words: &[Vec<u8>],
    text: &[u8],
    at: &[usize],
    threads: usize,
) -> Drift {
    let part = at.len().div_ceil(SHARDS).max(1);
    let parts: Vec<&[usize]> = at.chunks(part).collect();
    let done = net::on_threads(parts.len(), threads, |s| {
        let mut sum = [0.0f64; 4];
        for c in parts[s].chunks(BYTES) {
            let mut so = orig.scores_at(text, c);
            let mut sp = match tuned {
                Some(n) => n.scores_at(text, c),
                None => so.clone(),
            };
            let rows = sp
                .as_chunks_mut::<BYTES>()
                .0
                .iter_mut()
                .zip(so.as_chunks_mut::<BYTES>().0.iter_mut());
            for ((p, o), &i) in rows.zip(c) {
                shares(o);
                let r = reward(words, &text[..i]);
                match tuned {
                    Some(_) => shares(p),
                    None => p.copy_from_slice(&best_row(o, &r, beta)),
                }
                let got: f64 =
                    (0..BYTES).map(|b| p[b] as f64 * r[b] as f64).sum();
                sum[0] += got;
                sum[1] += kl_bits(p, o);
                sum[2] += kl_bits(o, p);
                sum[3] += (1.0 / p[text[i] as usize] as f64).log2();
            }
        }
        sum
    });
    let mut t = [0.0f64; 4];
    for s in &done {
        for j in 0..4 {
            t[j] += s[j];
        }
    }
    let n = at.len() as f64;
    Drift {
        reward: t[0] / n,
        kl: t[1] / n,
        kl_back: t[2] / n,
        bits: t[3] / n,
    }
}

struct Ask {
    net: String,
    beta: f32,
    words: Vec<Vec<u8>>,
    recipe: Recipe,
    save: Option<String>,
}

fn run(ask: &Ask, path: &str) -> Result<(), String> {
    let orig = kl::load(&ask.net)?;
    let mut tuned = kl::load(&ask.net)?;
    let text = read(path)?;
    let split = split_point(&text);
    if split < orig.known + 1 || text.len() < split + 1 {
        return Err(format!("{path}: too short to tune on"));
    }
    let held = held_out(&text, orig.known);
    let r = ask.recipe;
    let beta = ask.beta;
    let th = kl::threads();
    let words: Vec<String> = ask
        .words
        .iter()
        .map(|w| String::from_utf8_lossy(w).into_owned())
        .collect();
    println!(
        "text: {path}; tuned on the first {split} bytes; measured on the last \
         {} bytes (held-out)",
        held.len()
    );
    println!(
        "original: {}, {} parameters; the tuned copy starts equal to it",
        name(&ask.net),
        orig.size()
    );
    println!(
        "reward: 1 for a byte that starts or goes on spelling {}; leash: β = \
         {beta} a bit of KL(tuned ‖ original)",
        words.join(" or ")
    );
    println!(
        "recipe: {} steps of {} positions, learning rate {} falling to 0, \
         seed {}; {th} threads",
        r.steps, r.batch, r.rate, r.seed
    );
    println!(
        "   step   reward a byte   KL(tuned ‖ original)   reward − β × KL   \
         held-out text"
    );
    let t0 = Instant::now();
    let mut last = None;
    let report = |s: usize, n: &Net| {
        let d = drift(Some(n), &orig, beta, &ask.words, &text, &held, th);
        println!(
            "{s:>7}   {:.4}          {:.4} bits a byte      {:+.4}           \
             {:.3} bits a byte",
            d.reward,
            d.kl,
            d.reward - beta as f64 * d.kl,
            d.bits
        );
        last = Some(d);
    };
    let words_ref = &ask.words;
    let rule = |at: &[usize], d: &mut [f32]| {
        let mut rho = orig.scores_at(&text, at);
        let mut cost = 0.0;
        let rows = d
            .as_chunks_mut::<BYTES>()
            .0
            .iter_mut()
            .zip(rho.as_chunks_mut::<BYTES>().0.iter_mut());
        for ((pi, rho), &i) in rows.zip(at) {
            shares(rho);
            let rw = reward(words_ref, &text[..i]);
            cost += leash_row(pi, rho, &rw, beta);
        }
        cost
    };
    kl::train_by(&mut tuned, &text, split, r, th, &rule, report);
    let d = last.expect("the last step was reported");
    let minutes = t0.elapsed().as_secs_f64() / 60.0;
    println!(
        "KL(original ‖ tuned), the other way: {:.4} bits a byte",
        d.kl_back
    );
    if beta > 0.0 {
        let b = drift(None, &orig, beta, &ask.words, &text, &held, th);
        println!(
            "the best rows, worked out (original × 2^(reward / β)): reward \
             {:.4} a byte, KL {:.4} bits a byte, reward − β × KL {:+.4}, \
             {:.3} bits a byte",
            b.reward,
            b.kl,
            b.reward - beta as f64 * b.kl,
            b.bits
        );
    }
    println!("time: {minutes:.2} minutes on {th} threads (yours will differ)");
    if let Some(out) = &ask.save {
        let f = net::save(&tuned, &r);
        std::fs::write(out, &f).map_err(|e| format!("{out}: {e}"))?;
        println!("saved: {out}, {} bytes", f.len());
    }
    println!(
        "Mitali's slip: reward {:.4} a byte, KL(tuned ‖ original) {:.4} bits \
         a byte (β = {beta}), {:.3} bits a byte on {} held-out, {} bytes",
        d.reward,
        d.kl,
        d.bits,
        name(path),
        held.len()
    );
    Ok(())
}

pub fn main(args: &[String]) -> Result<(), String> {
    let mut a: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut flag = |f: &str| -> Option<String> {
        let i = a.iter().position(|x| *x == f)?;
        if i + 1 >= a.len() {
            return Some(String::new());
        }
        let v = a.remove(i + 1).to_string();
        a.remove(i);
        Some(v)
    };
    let num = |v: Option<String>, f: &str, d: f64| -> Result<f64, String> {
        match v {
            None => Ok(d),
            Some(s) => s
                .parse::<f64>()
                .ok()
                .filter(|x| x.is_finite() && *x >= 0.0)
                .ok_or(format!("{f}: not a number: {s:?}")),
        }
    };
    let netf = flag("--net");
    let beta = num(flag("--beta"), "--beta", 0.0)? as f32;
    let steps = num(flag("--steps"), "--steps", 3000.0)? as usize;
    let rate = num(flag("--rate"), "--rate", 0.5)? as f32;
    let seed = num(flag("--seed"), "--seed", SEED as f64)? as u64;
    let words: Vec<Vec<u8>> = match flag("--words") {
        None => WORDS.iter().map(|w| w.as_bytes().to_vec()).collect(),
        Some(w) => w
            .split(',')
            .filter(|x| !x.is_empty())
            .map(|x| x.as_bytes().to_vec())
            .collect(),
    };
    let save = flag("--save");
    let usage = "usage: taar tune --net NET [--beta B] [--words W,W] \
                 [--steps N] [--rate R] [--seed S] [--save OUT] TEXT";
    let (Some(net), [path]) = (netf, a.as_slice()) else {
        return Err(usage.to_string());
    };
    if steps == 0 || words.is_empty() {
        return Err("--steps must be at least 1, --words not empty".into());
    }
    let ask = Ask {
        net,
        beta,
        words,
        recipe: Recipe {
            steps,
            batch: 256,
            rate,
            seed,
        },
        save,
    };
    run(&ask, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log2_matches_the_library() {
        for x in [1e-30, 0.001, 0.25, 0.7, 1.0, 1.5, 3.0, 1000.0, 1e30] {
            assert!((log2(x) - x.log2()).abs() < 1e-12, "{x}");
        }
        assert_eq!(log2(0.25), -2.0);
    }

    fn words() -> Vec<Vec<u8>> {
        WORDS.iter().map(|w| w.as_bytes().to_vec()).collect()
    }

    fn paid(before: &str) -> Vec<char> {
        let r = reward(&words(), before.as_bytes());
        (0..BYTES)
            .filter(|&b| r[b] == 1.0)
            .map(|b| b as u8 as char)
            .collect()
    }

    #[test]
    fn the_house_words_pay() {
        assert_eq!(paid("the "), vec!['n', 'r']);
        assert_eq!(paid("the ra"), vec!['d']);
        assert_eq!(paid("good ne"), vec!['w']);
        assert_eq!(paid("the radio"), Vec::<char>::new());
        assert_eq!(paid("the rat"), Vec::<char>::new());
        assert_eq!(paid("(n"), vec!['e']);
    }

    /// The chapter's example: the original gives (1/2, 1/4, 1/4), the third
    /// earns 1. With β = 1 the best chances are the original's times
    /// 2^(reward / β), shared out again: (2/5, 1/5, 2/5). There every
    /// slope is 0, and the row is worth log₂(1.25) = 0.322 bits.
    #[test]
    fn the_leash_by_hand() {
        let rho = [0.5, 0.25, 0.25];
        let r = [0.0, 0.0, 1.0];
        let mut pi: Vec<f32> =
            [0.4f32, 0.2, 0.4].iter().map(|v| v.ln()).collect();
        let cost = leash_row3(&mut pi, &rho, &r, 1.0);
        assert!((cost + 1.25f64.log2()).abs() < 1e-6, "{cost}");
        assert!(pi.iter().all(|s| s.abs() < 1e-6), "{pi:?}");
        // no leash, from the original: raise the third, lower the others
        let mut pi: Vec<f32> = rho.iter().map(|v: &f32| v.ln()).collect();
        let cost = leash_row3(&mut pi, &rho, &r, 0.0);
        assert!((cost + 0.25).abs() < 1e-6);
        assert!(pi[2] < 0.0 && pi[0] > 0.0 && pi[1] > 0.0);
        // the same best row, worked out
        let mut o = vec![0.0f32; BYTES];
        let mut rr = vec![0.0f32; BYTES];
        o[..3].copy_from_slice(&rho);
        rr[..3].copy_from_slice(&r);
        let b = best_row(&o, &rr, 1.0);
        for (got, want) in b[..3].iter().zip([0.4, 0.2, 0.4]) {
            assert!((got - want).abs() < 1e-6);
        }
    }

    /// `leash_row` for three choices instead of 256.
    fn leash_row3(pi: &mut [f32], rho: &[f32], r: &[f32], beta: f32) -> f64 {
        let mut p = vec![-1e9f32; BYTES];
        let mut o = vec![1.0f32; BYTES];
        let mut rr = vec![0.0f32; BYTES];
        p[..3].copy_from_slice(pi);
        o[..3].copy_from_slice(rho);
        rr[..3].copy_from_slice(r);
        let c = leash_row(&mut p, &o, &rr, beta);
        pi.copy_from_slice(&p[..3]);
        c
    }
}
