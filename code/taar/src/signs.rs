//! Slopes sent as signs (chapter 16): chapter 9's network trained as if its
//! four shards were four machines that must send their slopes to each
//! other down a wire. Each machine sends, for every parameter, only the
//! sign of its slope (one binary digit), and for each block of slopes one
//! number, their average size. With a memory, each machine keeps what the
//! signs lost and adds it to its next slopes: Seide, Fu, Droppo, Li and Yu,
//! "1-Bit Stochastic Gradient Descent ...", Interspeech 2014, section 3
//! ("error feedback").
//!
//!   taar wire --signs [--forget | --full] [--hidden H] [--steps N]
//!                     [--block B] TEXT
//!        chapter 9's recipe on TEXT's first 90%, the slopes sent as signs
//!        with a memory (or, with --forget, without one; with --full, as
//!        32-binary-digit numbers); held-out bits a byte as it goes

use std::time::Instant;

use crate::data::split_point;
use crate::kl::{held_out, name, read, threads};
use crate::net::{self, BYTES, Net, Recipe, Rule, SEED, SHARDS, Seeded};
use crate::quant::{half, unhalf};

/// How the machines send their slopes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Send {
    /// Every slope as an f32: 32 binary digits.
    Full,
    /// A sign a slope, and one average size (an fp16) a block of `block`
    /// slopes; `memory` keeps what the signs lost for the next step.
    Signs { memory: bool, block: usize },
}

impl Send {
    /// The binary digits one machine sends for `n` slopes.
    pub fn digits(self, n: usize) -> u64 {
        match self {
            Send::Full => 32 * n as u64,
            Send::Signs { block, .. } => {
                n as u64 + 16 * n.div_ceil(block) as u64
            }
        }
    }
}

/// The four machines: how they send, and each one's memory of what its
/// signs lost.
pub struct Machines {
    pub send: Send,
    pub memory: Vec<Vec<f32>>,
}

impl Machines {
    pub fn new(send: Send, n: usize) -> Machines {
        let keep = matches!(send, Send::Signs { memory: true, .. });
        let memory = if keep {
            vec![vec![0.0; n]; SHARDS]
        } else {
            vec![]
        };
        Machines { send, memory }
    }
}

/// Each block of slopes as it arrives: every slope's sign times the
/// block's average size, the size rounded to an fp16 (chapter 14's `half`)
/// because that is what travels.
pub fn as_signs(g: &mut [f32], block: usize) {
    for b in g.chunks_mut(block) {
        let size = b.iter().map(|v| v.abs()).sum::<f32>() / b.len() as f32;
        let size = unhalf(half(size));
        for v in b.iter_mut() {
            *v = if *v >= 0.0 { size } else { -size };
        }
    }
}

/// One machine's slopes `g`, sent with a memory `m`: what was lost last
/// time is added first, the sum is sent as signs, and what the signs lose
/// now is kept for next time.
pub fn with_memory(g: &mut [f32], m: &mut [f32], block: usize) {
    for (g, m) in g.iter_mut().zip(m.iter_mut()) {
        *g += *m;
        *m = *g;
    }
    as_signs(g, block);
    for (g, m) in g.iter().zip(m.iter_mut()) {
        *m -= *g; // what was meant, less what was sent
    }
}

/// One step: chapter 9's `step_by`, except that each shard's slopes are
/// sent as `machines.send` says before the four are added, in order.
pub fn step(
    net: &mut Net,
    text: &[u8],
    at: &[usize],
    rate: f32,
    threads: usize,
    rule: &Rule,
    machines: &mut Machines,
) -> f64 {
    let back = net.sideways_weights();
    let part = at.len().div_ceil(SHARDS);
    let shards: Vec<&[usize]> = at.chunks(part).collect();
    let n = net.size();
    let netr: &Net = net;
    let mut results = net::on_threads(shards.len(), threads, |s| {
        let mut g = vec![0.0f32; n];
        let nats = netr.pass(text, shards[s], &back, Some(&mut g), rule);
        (g, nats)
    });
    if let Send::Signs { memory, block } = machines.send {
        for (s, r) in results.iter_mut().enumerate() {
            match memory {
                true => with_memory(&mut r.0, &mut machines.memory[s], block),
                false => as_signs(&mut r.0, block),
            }
        }
    }
    let scale = rate / at.len() as f32;
    let gs: Vec<&[f32]> = results.iter().map(|r| &r.0[..]).collect();
    let part = n.div_ceil(threads.clamp(1, 4));
    std::thread::scope(|sc| {
        for (c, ps) in net.p.chunks_mut(part).enumerate() {
            let gs = &gs;
            sc.spawn(move || {
                for (j, p) in ps.iter_mut().enumerate() {
                    let mut slope = 0.0;
                    for g in gs {
                        slope += g[c * part + j]; // shard 0, 1, 2, 3: in order
                    }
                    *p -= scale * slope;
                }
            });
        }
    });
    results.iter().map(|r| r.1).sum()
}

/// Train as chapter 9's `train` does, the same picks from the same seed,
/// with the slopes sent as `send` says. `report` sees step 0, 10 evenly
/// spaced steps and the last.
pub fn train(
    net: &mut Net,
    text: &[u8],
    train: usize,
    recipe: Recipe,
    threads: usize,
    send: Send,
    mut report: impl FnMut(usize, &Net),
) {
    let k = net.known;
    let rule = |a: &[usize], d: &mut [f32]| net::came(text, a, d);
    let mut machines = Machines::new(send, net.size());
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
        let r = recipe.rate * left;
        step(net, text, &at, r, threads, &rule, &mut machines);
    }
}

/// What `taar wire --signs` was asked for.
pub struct Ask {
    pub send: Send,
    pub hidden: usize,
    pub steps: usize,
}

/// `taar wire --signs ... TEXT`: the run, its held-out bits, its slip.
pub fn run(ask: &Ask, path: &str) -> Result<(), String> {
    let text = read(path)?;
    let split = split_point(&text);
    let mut net = Net::new(8, 16, ask.hidden, SEED);
    if split < net.known + 1 || text.len() < split + 1 {
        return Err(format!("{path}: too short to train on"));
    }
    let held = held_out(&text, net.known);
    let r = Recipe {
        steps: ask.steps,
        batch: BYTES,
        rate: 0.5,
        seed: SEED,
    };
    let th = threads();
    let n = net.size();
    let each = ask.send.digits(n);
    println!(
        "text: {path}, {} bytes; training text: the first {split} bytes; \
         held-out text: the last {} bytes",
        text.len(),
        held.len()
    );
    println!(
        "network: 8 bytes known, 16 numbers a byte, two hidden layers of {}: \
         {n} parameters; chapter 9's recipe, {} steps, seed {SEED}",
        ask.hidden, r.steps
    );
    match ask.send {
        Send::Full => println!(
            "sent: each of {SHARDS} machines sends every slope as an f32, \
             32 binary digits: {each} binary digits a step"
        ),
        Send::Signs { memory, block } => println!(
            "sent: each of {SHARDS} machines sends every slope's sign, 1 \
             binary digit, and one fp16 average size a block of {block}: \
             {n} + 16 × {} = {each} binary digits a step; {}",
            n.div_ceil(block),
            if memory {
                "what the signs lose is kept and added next step"
            } else {
                "what the signs lose is forgotten"
            }
        ),
    }
    println!("   step   held-out text      binary digits sent   minutes");
    let t0 = Instant::now();
    let mut last = 0.0;
    train(&mut net, &text, split, r, th, ask.send, |s, nt| {
        last = net::bits(nt, &text, &held, th) / held.len() as f64;
        println!(
            "{s:>7}   {last:.3} bits a byte  {:>18}   {:>6.2}",
            SHARDS as u64 * each * s as u64,
            t0.elapsed().as_secs_f64() / 60.0
        );
    });
    let how = match ask.send {
        Send::Full => "slopes sent in full".to_string(),
        Send::Signs { memory: true, .. } => {
            "slopes sent as signs, with a memory".to_string()
        }
        Send::Signs { memory: false, .. } => {
            "slopes sent as signs, no memory".to_string()
        }
    };
    println!(
        "Mitali's slip: {last:.3} bits a byte (held-out, {n} parameters after \
         {} steps, {how}, {each} binary digits a machine a step), {} last \
         10%, {} bytes",
        r.steps,
        name(path),
        held.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_becomes_signs_times_its_average_size() {
        // section 16.9: 0.3, -0.1, 0.2, 0.4 have average size 0.25
        let mut g = [0.3f32, -0.1, 0.2, 0.4];
        as_signs(&mut g, 4);
        let s = unhalf(half(0.25));
        assert_eq!(g, [s, -s, s, s]);
    }

    #[test]
    fn the_memory_keeps_what_the_signs_lost() {
        let mut g = [0.3f32, -0.1, 0.2, 0.4];
        let mut m = [0.0f32; 4];
        with_memory(&mut g, &mut m, 4);
        let want = [0.05f32, 0.15, -0.05, 0.15];
        for (m, w) in m.iter().zip(want) {
            assert!((m - w).abs() < 1e-6, "{m} against {w}");
        }
        // what was sent and what was kept add up to what was meant
        for ((g, m), w) in g.iter().zip(&m).zip([0.3f32, -0.1, 0.2, 0.4]) {
            assert!((g + m - w).abs() < 1e-6);
        }
    }

    #[test]
    fn digits_a_step() {
        let s = Send::Signs {
            memory: true,
            block: 256,
        };
        assert_eq!(s.digits(33152), 33152 + 16 * 130);
        assert_eq!(Send::Full.digits(33152), 32 * 33152);
    }

    #[test]
    fn sent_in_full_is_chapter_9s_step() {
        let text: Vec<u8> = b"MANY HAPPY RETURNS OF THE DAY STOP ".repeat(20);
        let mut a = Net::new(8, 4, 8, SEED);
        let mut b = Net::new(8, 4, 8, SEED);
        let at: Vec<usize> = (8..72).collect();
        let rule = |x: &[usize], d: &mut [f32]| net::came(&text, x, d);
        let mut m = Machines::new(Send::Full, a.size());
        step(&mut a, &text, &at, 0.5, 2, &rule, &mut m);
        net::step(&mut b, &text, &at, 0.5, 2);
        assert_eq!(a.p, b.p);
    }
}
