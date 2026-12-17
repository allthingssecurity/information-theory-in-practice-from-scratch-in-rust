//! A small network that guesses (chapter 9): the bytes before a byte go in,
//! a chance for every one of the 256 possible next bytes comes out, and
//! the numbers in between are learned from text by stepping downhill. Its
//! only job is to guess the next byte, the job chapter 6's counts did.
//!
//!   taar train --toy [--rate R] [--steps N]   Gopal dadu's register, by a
//!                                             network of 6 weights
//!   taar train [--steps N] [--rate R] [--seed S] [--known K]
//!              [--hidden H] [--first F] [--capitals] [--save OUT] TEXT
//!                    the byte guesser trained on TEXT's first 90%, its
//!                    loss on both parts, in bits a byte, as it goes
//!   taar train --load NET --against K TEXT   the held-out bytes, by what
//!                    chapter 6's counts (K bytes known) had seen
//!   taar train --load NET --show MESSAGE     MESSAGE byte by byte
//!
//! Floating point (f32) is used here, as in every model; to make a run the
//! same on every machine, the steps and the seed are fixed, each batch is
//! cut into the same four shards whatever the number of threads, and e^x
//! and tanh are computed from + and × alone (`exp`, `tanh` below).

use std::path::Path;
use std::time::Instant;

use crate::data::split_point;
use crate::model::Adaptive;
use crate::ppl::surprises;

/// One score, and one share, for every possible next byte.
pub const BYTES: usize = 256;
/// Every batch is cut into this many shards, whatever the threads.
pub const SHARDS: usize = 4;
/// The seed taar uses when none is given: 14 July 2013, the day of Gopal
/// dadu's last telegram.
pub const SEED: u64 = 20130714;

/// Random numbers from a seed: splitmix64 (Steele, Lea and Flood, 2014).
/// Whole-number arithmetic only, so a seed gives the same numbers on every
/// machine.
pub struct Seeded(u64);

impl Seeded {
    pub fn new(seed: u64) -> Seeded {
        Seeded(seed)
    }
    pub fn draw(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// A number between -1 and 1.
    pub fn between(&mut self) -> f32 {
        let u = (self.draw() >> 40) as f32 / (1u64 << 24) as f32;
        2.0 * u - 1.0
    }
    /// A whole number from 0 up to (not including) `n`.
    pub fn below(&mut self, n: usize) -> usize {
        (self.draw() % n as u64) as usize
    }
}

/// e to the power x, made of + and × only, so that every machine rounds it
/// the same way (Rust's own exp asks the operating system's library, and
/// two libraries may differ in the last binary digit). x = k × ln 2 + r,
/// so e^x = 2^k × e^r, and e^r for a small r is 1 + r + r²/2 + ... + r⁶/720.
pub fn exp(x: f32) -> f32 {
    let x = x.clamp(-87.0, 88.0);
    let k = (x * std::f32::consts::LOG2_E + 0.5).floor();
    let r = x - k * 0.693_145_75 - k * 1.428_606_8e-6; // ln 2 in two parts
    let mut p = 1.0 / 720.0;
    for c in [120.0, 24.0, 6.0, 2.0, 1.0, 1.0] {
        p = p * r + 1.0 / c;
    }
    p * f32::from_bits(((k as i32 + 127) as u32) << 23) // × 2^k
}

/// tanh: squashes any number into the range from -1 to 1.
/// tanh(x) = (e^2x - 1) / (e^2x + 1).
pub fn tanh(x: f32) -> f32 {
    if x.abs() > 9.0 {
        return x.signum(); // within 1e-7 of ±1 already
    }
    let e = exp(2.0 * x);
    (e - 1.0) / (e + 1.0)
}

/// Scores into shares (softmax): e to the power of each score, each
/// divided by their total, so the shares are positive and add to 1. The
/// biggest score is taken off every score first: that changes no share
/// (each e^x is divided by the same e^m) and keeps e^x from overflowing.
pub fn shares(scores: &mut [f32]) {
    let m = scores.iter().fold(f32::MIN, |a, &b| a.max(b));
    let mut total = 0.0;
    for s in scores.iter_mut() {
        *s = exp(*s - m);
        total += *s;
    }
    for s in scores.iter_mut() {
        *s /= total;
    }
}

/// The weighted sums of a layer, for a block of rows: each output adds
/// every input times its weight. `x` holds rows of `n_in` inputs, `w` one
/// row of `n_out` weights for each input, and `y` rows of `n_out` outputs
/// (each already holding its bias).
pub fn weighted_sums(x: &[f32], w: &[f32], y: &mut [f32], n_in: usize) {
    let n_out = w.len() / n_in;
    for (xr, yr) in x.chunks_exact(n_in).zip(y.chunks_exact_mut(n_out)) {
        for (&a, wk) in xr.iter().zip(w.chunks_exact(n_out)) {
            for (y, &w) in yr.iter_mut().zip(wk) {
                *y += a * w;
            }
        }
    }
}

/// The weights' slopes: a weight from input k to output j moved output j
/// by input k for each unit it grew, so its slope is input k times output
/// j's slope, added over the rows of the block.
pub fn weight_slopes(x: &[f32], d: &[f32], g: &mut [f32], n_in: usize) {
    let n_out = g.len() / n_in;
    for (xr, dr) in x.chunks_exact(n_in).zip(d.chunks_exact(n_out)) {
        for (&a, gk) in xr.iter().zip(g.chunks_exact_mut(n_out)) {
            for (g, &d) in gk.iter_mut().zip(dr) {
                *g += a * d;
            }
        }
    }
}

/// A layer's weights turned on their side: row j holds the weights into
/// output j. The way back multiplies by these (`weighted_sums` again).
fn sideways(w: &[f32], n_in: usize) -> Vec<f32> {
    let n_out = w.len() / n_in;
    let mut t = vec![0.0; w.len()];
    for k in 0..n_in {
        for j in 0..n_out {
            t[j * n_in + k] = w[k * n_out + j];
        }
    }
    t
}

/// Where one layer's weights and biases sit in the network's one list of
/// parameters.
#[derive(Clone, Copy)]
struct Layer {
    w: usize,
    b: usize,
    n_in: usize,
    n_out: usize,
}

/// What a step is judged by: given the positions of a shard and their
/// scores (256 a position, row after row), turn every score into the
/// cost's slope for it, in place, and return the cost.
pub type Rule<'a> = dyn Fn(&[usize], &mut [f32]) -> f64 + Sync + 'a;

/// Chapter 9's cost: the surprise of the byte that came, in nats; each
/// score's slope is its share, less 1 if its byte came.
pub fn came(text: &[u8], at: &[usize], d: &mut [f32]) -> f64 {
    let mut nats = 0.0;
    for (row, &i) in d.as_chunks_mut::<BYTES>().0.iter_mut().zip(at) {
        shares(row);
        let came = text[i] as usize;
        nats -= (row[came] as f64).ln();
        row[came] -= 1.0; // each score's slope: share, less 1 if it came
    }
    nats
}

/// The byte guesser: `known` bytes before, each looked up as `width`
/// numbers (its embedding), then two hidden layers of `hidden` numbers
/// squashed by tanh, then 256 scores. All its parameters are one list.
pub struct Net {
    pub known: usize,
    pub width: usize,
    pub hidden: usize,
    layers: Vec<Layer>,
    pub p: Vec<f32>,
}

impl Net {
    /// A network with every parameter a random number from the seed: the
    /// embeddings between -0.5 and 0.5, each weight between -a and a with
    /// a = √(3 / its layer's inputs), so a weighted sum starts at about the
    /// size of one input; the biases 0.
    pub fn new(known: usize, width: usize, hidden: usize, seed: u64) -> Net {
        let mut layers = Vec::new();
        let mut at = BYTES * width;
        let mut n_in = known * width;
        for n_out in [hidden, hidden, BYTES] {
            layers.push(Layer {
                w: at,
                b: at + n_in * n_out,
                n_in,
                n_out,
            });
            at += n_in * n_out + n_out;
            n_in = n_out;
        }
        let mut p = vec![0.0; at];
        let mut r = Seeded::new(seed);
        for v in &mut p[..BYTES * width] {
            *v = 0.5 * r.between();
        }
        for l in &layers {
            let a = (3.0 / l.n_in as f32).sqrt();
            for v in &mut p[l.w..l.b] {
                *v = a * r.between();
            }
        }
        Net {
            known,
            width,
            hidden,
            layers,
            p,
        }
    }

    /// How many parameters: the network's size.
    pub fn size(&self) -> usize {
        self.p.len()
    }

    /// Multiply-adds for one example's guess: for the speed line.
    pub fn work(&self) -> usize {
        self.layers.iter().map(|l| l.n_in * l.n_out).sum()
    }

    /// The inputs for the bytes at `at`: the embeddings of the `known`
    /// bytes before each, side by side.
    fn inputs(&self, text: &[u8], at: &[usize]) -> Vec<f32> {
        let (k, w) = (self.known, self.width);
        let mut x = vec![0.0; at.len() * k * w];
        for (row, &i) in x.chunks_exact_mut(k * w).zip(at) {
            for (slot, &b) in row.chunks_exact_mut(w).zip(&text[i - k..i]) {
                let b = b as usize;
                slot.copy_from_slice(&self.p[b * w..(b + 1) * w]);
            }
        }
        x
    }

    /// The way forward for the bytes at `at`: each layer's weighted sums
    /// (its biases first), tanh on the hidden layers. Returns every layer's
    /// numbers, the inputs first and the 256 scores of each byte last.
    fn forward(&self, text: &[u8], at: &[usize]) -> Vec<Vec<f32>> {
        let mut out = vec![self.inputs(text, at)];
        for (n, l) in self.layers.iter().enumerate() {
            let bias = &self.p[l.b..l.b + l.n_out];
            let mut y: Vec<f32> =
                at.iter().flat_map(|_| bias.iter().copied()).collect();
            weighted_sums(&out[n], &self.p[l.w..l.b], &mut y, l.n_in);
            if n + 1 < self.layers.len() {
                y.iter_mut().for_each(|v| *v = tanh(*v));
            }
            out.push(y);
        }
        out
    }

    /// The 256 scores of the next byte after `before` (at least `known`
    /// bytes), before softmax turns them into shares.
    pub fn scores(&self, before: &[u8]) -> Vec<f32> {
        self.forward(before, &[before.len()]).pop().unwrap()
    }

    /// The chances of the next byte after `before` (at least `known` bytes).
    pub fn chances(&self, before: &[u8]) -> Vec<f32> {
        let mut s = self.scores(before);
        shares(&mut s);
        s
    }

    /// The 256 scores of each byte at `at`, before softmax, row after row.
    pub fn scores_at(&self, text: &[u8], at: &[usize]) -> Vec<f32> {
        self.forward(text, at).pop().unwrap()
    }

    /// The bytes at `at`, guessed and judged by `rule`, which turns every
    /// row of 256 scores into the cost's slope for each score and returns
    /// the cost. With `slopes`, the way back too: every parameter's slope
    /// for this cost is added into `slopes`. `back` holds each layer's
    /// weights sideways.
    pub fn pass(
        &self,
        text: &[u8],
        at: &[usize],
        back: &[Vec<f32>],
        slopes: Option<&mut [f32]>,
        rule: &Rule,
    ) -> f64 {
        let mut acts = self.forward(text, at);
        let mut d = acts.pop().unwrap(); // the scores
        let cost = rule(at, &mut d);
        let Some(g) = slopes else { return cost };
        for (n, l) in self.layers.iter().enumerate().rev() {
            for dr in d.chunks_exact(l.n_out) {
                for (gb, &v) in g[l.b..l.b + l.n_out].iter_mut().zip(dr) {
                    *gb += v; // a bias moves its score by 1 a unit
                }
            }
            weight_slopes(&acts[n], &d, &mut g[l.w..l.b], l.n_in);
            let mut dx = vec![0.0; at.len() * l.n_in];
            weighted_sums(&d, &back[n], &mut dx, l.n_out); // blame passed back
            if n > 0 {
                for (v, &t) in dx.iter_mut().zip(&acts[n]) {
                    *v *= 1.0 - t * t; // through tanh: its slope, 1 - tanh²
                }
            }
            d = dx;
        }
        let (k, w) = (self.known, self.width);
        for (dr, &i) in d.chunks_exact(k * w).zip(at) {
            for (ds, &b) in dr.chunks_exact(w).zip(&text[i - k..i]) {
                let e = &mut g[b as usize * w..(b as usize + 1) * w];
                e.iter_mut().zip(ds).for_each(|(e, &v)| *e += v);
            }
        }
        cost
    }

    /// Each layer's weights sideways, one thread a layer (three).
    pub fn sideways_weights(&self) -> Vec<Vec<f32>> {
        std::thread::scope(|sc| {
            let hs: Vec<_> = (self.layers.iter())
                .map(|l| sc.spawn(move || sideways(&self.p[l.w..l.b], l.n_in)))
                .collect();
            hs.into_iter().map(|h| h.join().expect("a layer")).collect()
        })
    }
}

/// The surprise of the bytes at `at`, in bits, added. The positions are cut
/// into SHARDS fixed parts and the parts' sums added in order, so the
/// total is the same whatever the number of threads.
pub fn bits(net: &Net, text: &[u8], at: &[usize], threads: usize) -> f64 {
    let part = at.len().div_ceil(SHARDS).max(1);
    let parts: Vec<&[usize]> = at.chunks(part).collect();
    let sums = on_threads(parts.len(), threads, |s| {
        let none: Vec<Vec<f32>> = Vec::new();
        parts[s]
            .chunks(BYTES)
            .map(|c| net.pass(text, c, &none, None, &|a, d| came(text, a, d)))
            .sum::<f64>()
    });
    sums.iter().sum::<f64>() / std::f64::consts::LN_2
}

/// Run `job` for shards 0 to n - 1 on at most `threads` threads (at most
/// 4); the results come back in shard order.
pub fn on_threads<T: Send>(
    n: usize,
    threads: usize,
    job: impl Fn(usize) -> T + Sync,
) -> Vec<T> {
    let threads = threads.clamp(1, 4);
    let job = &job;
    let mut out: Vec<(usize, T)> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                sc.spawn(move || {
                    (t..n).step_by(threads).map(|s| (s, job(s))).collect()
                })
            })
            .collect();
        hs.into_iter()
            .flat_map(|h: std::thread::ScopedJoinHandle<Vec<(usize, T)>>| {
                h.join().expect("a shard's thread")
            })
            .collect()
    });
    out.sort_by_key(|x| x.0);
    out.into_iter().map(|x| x.1).collect()
}

/// One step downhill on a batch of positions: each of the four shards adds
/// up its own slopes; the shards' slopes are added in order (shard 0, 1,
/// 2, 3), averaged over the batch, and every parameter moves by `rate`
/// times its slope, downhill. Returns the batch's surprise in nats.
pub fn step(
    net: &mut Net,
    text: &[u8],
    at: &[usize],
    rate: f32,
    threads: usize,
) -> f64 {
    step_by(net, text, at, rate, threads, &|a, d| came(text, a, d))
}

/// One step downhill on any cost: `rule` judges each shard's scores.
pub fn step_by(
    net: &mut Net,
    text: &[u8],
    at: &[usize],
    rate: f32,
    threads: usize,
    rule: &Rule,
) -> f64 {
    let back = net.sideways_weights();
    let part = at.len().div_ceil(SHARDS);
    let shards: Vec<&[usize]> = at.chunks(part).collect();
    let n = net.size();
    let netr: &Net = net;
    let results = on_threads(shards.len(), threads, |s| {
        let mut g = vec![0.0f32; n];
        let nats = netr.pass(text, shards[s], &back, Some(&mut g), rule);
        (g, nats)
    });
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

/// What a training run is told: how many steps, how many examples a step,
/// how big the first step is (it falls in a straight line to 0 by the
/// last), and the seed that picks the examples.
#[derive(Clone, Copy)]
pub struct Recipe {
    pub steps: usize,
    pub batch: usize,
    pub rate: f32,
    pub seed: u64,
}

/// One point of the loss curve.
pub struct Point {
    pub step: usize,
    pub examples: u64,
    pub train: f64,
    pub held: f64,
    pub seconds: f64,
}

/// Train `net` on `text[..train]`, `recipe.steps` steps. At 10 evenly
/// spaced steps (and the first), measure the bits a byte on a
/// sample of the training text and on the held-out positions, and hand the
/// point to `report`.
pub fn train(
    net: &mut Net,
    text: &[u8],
    train: usize,
    held: &[usize],
    recipe: Recipe,
    threads: usize,
    mut report: impl FnMut(&Point),
) -> f64 {
    let k = net.known;
    // the same number of training positions as held-out ones, evenly spread
    let n = held.len();
    let sample: Vec<usize> = (0..n).map(|i| k + i * (train - k) / n).collect();
    let mut pick = Seeded::new(recipe.seed ^ 0x7461_6172); // "taar"
    let t0 = Instant::now();
    let mut busy = 0.0;
    let every = (recipe.steps / 10).max(1);
    for s in 0..=recipe.steps {
        if s % every == 0 || s == recipe.steps {
            report(&Point {
                step: s,
                examples: (s * recipe.batch) as u64,
                train: bits(net, text, &sample, threads) / n as f64,
                held: bits(net, text, held, threads) / n as f64,
                seconds: t0.elapsed().as_secs_f64(),
            });
        }
        if s == recipe.steps {
            break;
        }
        let at: Vec<usize> = (0..recipe.batch)
            .map(|_| k + pick.below(train - k))
            .collect();
        let left = (recipe.steps - s) as f32 / recipe.steps as f32;
        let t = Instant::now();
        step(net, text, &at, recipe.rate * left, threads);
        busy += t.elapsed().as_secs_f64();
    }
    busy
}

/// The file a trained network is saved in: the name `taarN`, its shape
/// (bytes known, numbers a byte, hidden width: 4 bytes each), the seed and
/// the steps that made it (8 bytes each), then every parameter as 4 bytes
/// (f32, little-endian), in the order of `Net::p`.
pub fn save(net: &Net, recipe: &Recipe) -> Vec<u8> {
    let mut out = b"taarN".to_vec();
    for v in [net.known, net.width, net.hidden] {
        out.extend((v as u32).to_le_bytes());
    }
    out.extend(recipe.seed.to_le_bytes());
    out.extend((recipe.steps as u64).to_le_bytes());
    for v in &net.p {
        out.extend(v.to_le_bytes());
    }
    out
}

/// Read a saved network back: the network, its seed and its steps.
pub fn load(file: &[u8]) -> Result<(Net, u64, u64), String> {
    let bad = || "not a network saved by taar train".to_string();
    if file.len() < 33 || &file[..5] != b"taarN" {
        return Err(bad());
    }
    let u32_at = |i: usize| {
        u32::from_le_bytes(file[i..i + 4].try_into().unwrap()) as usize
    };
    let u64_at =
        |i: usize| u64::from_le_bytes(file[i..i + 8].try_into().unwrap());
    let (known, width, hidden) = (u32_at(5), u32_at(9), u32_at(13));
    if known == 0 || known > 64 || width == 0 || width > 64 || hidden == 0 {
        return Err(bad());
    }
    if hidden > 4096 {
        return Err(bad());
    }
    let mut net = Net::new(known, width, hidden, 0);
    let rest = &file[33..];
    if rest.len() != 4 * net.size() {
        return Err(bad());
    }
    for (v, b) in net.p.iter_mut().zip(rest.as_chunks::<4>().0) {
        *v = f32::from_le_bytes(*b);
    }
    Ok((net, u64_at(17), u64_at(25)))
}

/// The toy of sections 9.2 and 9.3: two inputs (T is 1, 0 and Q is 0, 1),
/// three scores (H, E, U), six weights and no biases.
pub const TOY: [[f32; 3]; 2] = [[1.0, 0.0, -1.0], [-1.0, -1.0, 2.0]];

/// Gopal dadu's register, the rows of T and Q (chapter 3): T then H 4
/// times, T then E 4 times, Q then U 4 times. (input, letter that came)
fn register() -> Vec<([f32; 2], usize)> {
    let (t, q) = ([1.0, 0.0], [0.0, 1.0]);
    let mut r = vec![(t, 0); 4];
    r.extend([(t, 1); 4]);
    r.extend([(q, 2); 4]);
    r
}

/// One step of the toy on the whole register; returns its cost before the
/// step, in bits a letter.
pub fn toy_step(w: &mut [f32; 6], rate: f32) -> f64 {
    let reg = register();
    let mut g = [0.0f32; 6];
    let mut bits = 0.0;
    for (x, came) in &reg {
        let mut s = [0.0f32; 3];
        weighted_sums(x, &w[..], &mut s, 2);
        shares(&mut s);
        bits += (1.0 / s[*came] as f64).log2();
        s[*came] -= 1.0;
        weight_slopes(x, &s, &mut g, 2);
    }
    for (w, g) in w.iter_mut().zip(g) {
        *w -= rate * g / reg.len() as f32;
    }
    bits / reg.len() as f64
}

fn toy(rate: f32, steps: usize) {
    let names = ["H", "E", "U"];
    let mut w = [0.0f32; 6];
    w[..3].copy_from_slice(&TOY[0]);
    w[3..].copy_from_slice(&TOY[1]);
    println!(
        "network: 2 inputs (T is 1 0, Q is 0 1), 3 scores (H E U), 6 weights"
    );
    println!(
        "text: Gopal dadu's register, 12 pairs: T then H 4, T then E 4, Q then U 4"
    );
    for (name, x) in [("T", [1.0, 0.0]), ("Q", [0.0, 1.0])] {
        let mut s = [0.0f32; 3];
        weighted_sums(&x, &w, &mut s, 2);
        let scores = s;
        shares(&mut s);
        let row: Vec<String> = (0..3)
            .map(|j| format!("{} {:+.3} {:.3}", names[j], scores[j], s[j]))
            .collect();
        println!("after {name}: score and share  {}", row.join("   "));
    }
    println!("learning rate {rate}; every step uses all 12 pairs");
    println!(" step  bits a letter   weights from T (H E U)   from Q (H E U)");
    for s in 0..=steps {
        let before = w;
        let bits = toy_step(&mut w, if s < steps { rate } else { 0.0 });
        println!(
            "{s:>5}  {bits:>13.3}   {:+.3} {:+.3} {:+.3}   {:+.3} {:+.3} {:+.3}",
            before[0], before[1], before[2], before[3], before[4], before[5]
        );
    }
    println!(
        "the best any chances can do on the register: 8 / 12 = 0.667 bits a letter"
    );
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

fn name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map_or(path.to_string(), |n| n.to_string_lossy().into_owned())
}

fn threads() -> usize {
    std::env::var("THREADS")
        .ok()
        .and_then(|t| t.parse().ok())
        .unwrap_or(4)
        .clamp(1, 4)
}

/// What `taar train` was asked for.
struct Ask {
    recipe: Recipe,
    known: usize,
    width: usize,
    hidden: usize,
    first: Option<usize>,
    capitals: bool,
    save: Option<String>,
}

/// `taar train ... TEXT`: the run, its loss curve, its slip.
fn run(ask: &Ask, path: &str) -> Result<(), String> {
    let mut text = read(path)?;
    if ask.capitals {
        text.make_ascii_uppercase(); // a and A as one, as telegrams were sent
    }
    let split = split_point(&text);
    let train_end = ask.first.map_or(split, |f| f.min(split));
    if train_end < ask.known + 1 || text.len() < split + 1 {
        return Err(format!("{path}: too short to train on"));
    }
    let held: Vec<usize> = (split.max(ask.known)..text.len()).collect();
    let mut net = Net::new(ask.known, ask.width, ask.hidden, ask.recipe.seed);
    let r = ask.recipe;
    let th = threads();
    println!(
        "text: {path}{}, {} bytes; training text: the first {train_end} bytes; \
         held-out text: the last {} bytes",
        if ask.capitals { ", a and A as one" } else { "" },
        text.len(),
        held.len()
    );
    println!(
        "network: {} bytes known, {} numbers a byte, two hidden layers of {}, \
         {BYTES} scores: {} parameters",
        net.known,
        net.width,
        net.hidden,
        net.size()
    );
    println!(
        "recipe: {} steps of {} examples ({SHARDS} shards of {}), learning \
         rate {} falling to 0, seed {}; {th} threads",
        r.steps,
        r.batch,
        r.batch.div_ceil(SHARDS),
        r.rate,
        r.seed
    );
    println!(
        "   step    epochs   training text      held-out text      minutes"
    );
    let mut last = (0.0, 0.0);
    let busy = train(&mut net, &text, train_end, &held, r, th, |p| {
        println!(
            "{:>7}  {:>8.2}   {:.3} bits a byte  {:.3} bits a byte  {:>6.2}",
            p.step,
            p.examples as f64 / train_end as f64,
            p.train,
            p.held,
            p.seconds / 60.0
        );
        last = (p.train, p.held);
    });
    let all: Vec<usize> = (ask.known..train_end).collect();
    let whole = bits(&net, &text, &all, th) / all.len() as f64;
    println!(
        "the whole training text: {whole:.3} bits a byte; the held-out text: \
         {:.3}; the gap: {:.3}",
        last.1,
        last.1 - whole
    );
    println!(
        "loss on the held-out text: {:.3} × 0.6931 = {:.3} nats a byte",
        last.1,
        last.1 * std::f64::consts::LN_2
    );
    let flops = 6.0 * net.work() as f64 * (r.steps * r.batch) as f64;
    println!(
        "speed: {:.1} minutes of steps, {:.0} examples a second, {:.0} \
         GFLOP/s on {th} threads (yours will differ)",
        busy / 60.0,
        (r.steps * r.batch) as f64 / busy,
        flops / busy / 1e9
    );
    if let Some(out) = &ask.save {
        let f = save(&net, &r);
        std::fs::write(out, &f).map_err(|e| format!("{out}: {e}"))?;
        println!("saved: {out}, {} bytes", f.len());
    }
    println!(
        "Mitali's slip: {:.3} bits a byte (held-out, a network of {} \
         parameters after {} steps, seed {}), {} last 10%, {} bytes",
        last.1,
        net.size(),
        r.steps,
        r.seed,
        name(path),
        held.len()
    );
    Ok(())
}

/// `taar train --load NET --against K TEXT`: the held-out bytes priced by
/// the network and by chapter 6's counts (K bytes known, read on the
/// first 90%, then fixed), sorted by what the counts had seen.
fn against(net: &Net, k: usize, path: &str) -> Result<(), String> {
    let text = read(path)?;
    let split = split_point(&text);
    let held = &text[split..];
    let mut model = Adaptive::new(k);
    model.read(&text[..split]);
    let counts = surprises(&model, held);
    let at: Vec<usize> = (split..text.len()).collect();
    let th = threads();
    let mut mine = vec![0.0; at.len()];
    let part = at.len().div_ceil(SHARDS);
    let parts: Vec<&[usize]> = at.chunks(part).collect();
    let pieces = on_threads(parts.len(), th, |s| {
        parts[s]
            .iter()
            .map(|&i| {
                let c = net.chances(&text[i - net.known..i]);
                (1.0 / c[text[i] as usize] as f64).log2()
            })
            .collect::<Vec<f64>>()
    });
    for (m, v) in mine.iter_mut().zip(pieces.into_iter().flatten()) {
        *m = v;
    }
    // 0: the K bytes before were seen, and this byte after them; 1: seen,
    // but never this byte after them; 2: the K bytes never seen together
    let mut groups = [(0usize, 0.0f64, 0.0f64, 0.0f64); 3];
    for i in 0..held.len() {
        let said = model.said(&held[..i], held[i]);
        let g = if said.known < k.min(i) {
            2
        } else if said.seen == 0 {
            1
        } else {
            0
        };
        let half = 0.5 * (0.5f64.powf(counts[i]) + 0.5f64.powf(mine[i]));
        groups[g].0 += 1;
        groups[g].1 += counts[i];
        groups[g].2 += mine[i];
        groups[g].3 += (1.0 / half).log2();
    }
    println!(
        "text: {path} (its last 10%, the held-out text), {} bytes",
        held.len()
    );
    println!(
        "counts: chapter 6's model, up to {k} bytes known, read on the first \
         90%, fixed; network: {} parameters, {} bytes known",
        net.size(),
        net.known
    );
    println!(
        "the held-out bytes, by what the counts had seen    bytes    counts  \
         network  half each"
    );
    let label = [
        format!("the {k} bytes before, and this byte after them"),
        format!("the {k} bytes before, never this byte after them"),
        format!("never the {k} bytes before together"),
    ];
    let mut all = (0usize, 0.0, 0.0, 0.0);
    for (g, l) in groups.iter().zip(&label) {
        println!(
            "  {l:<48} {:>6}    {:.3}    {:.3}    {:.3}",
            g.0,
            g.1 / g.0.max(1) as f64,
            g.2 / g.0.max(1) as f64,
            g.3 / g.0.max(1) as f64
        );
        all = (all.0 + g.0, all.1 + g.1, all.2 + g.2, all.3 + g.3);
    }
    let n = all.0 as f64;
    println!(
        "  {:<48} {:>6}    {:.3}    {:.3}    {:.3}",
        "all (bits a byte)",
        all.0,
        all.1 / n,
        all.2 / n,
        all.3 / n
    );
    println!(
        "Mitali's slip: {:.3} bits a byte (the network), {:.3} (counts, up to \
         {k} bytes known), {:.3} (each byte's chance half from each), {} \
         held-out, {} bytes",
        all.2 / n,
        all.1 / n,
        all.3 / n,
        name(path),
        all.0
    );
    Ok(())
}

/// `taar train --load NET --show MESSAGE`: each byte's chance and surprise.
/// The bytes before the message's first are taken as line ends, as if the
/// message began a new paragraph.
fn show(net: &Net, path: &str) -> Result<(), String> {
    let mut msg = read(path)?;
    while msg.last().is_some_and(|c| *c == b'\n' || *c == b'\r') {
        msg.pop();
    }
    if msg.is_empty() {
        return Err(format!("{path}: nothing to guess"));
    }
    let mut t = vec![b'\n'; net.known];
    t.extend(&msg);
    println!(
        "message: {path}, {} bytes; before its first byte, {} line ends",
        msg.len(),
        net.known
    );
    println!("  #  byte   chance  surprise   the network's first guess");
    let mut total = 0.0;
    for i in net.known..t.len() {
        let c = net.chances(&t[i - net.known..i]);
        let b = t[i] as usize;
        let s = (1.0 / c[b] as f64).log2();
        total += s;
        let best = (0..BYTES).max_by(|&x, &y| c[x].total_cmp(&c[y])).unwrap();
        println!(
            "{:>3}  {:<5}  {:.4}  {s:>6.3} bits  {} ({:.3})",
            i - net.known + 1,
            shown(b as u8),
            c[b],
            shown(best as u8),
            c[best]
        );
    }
    println!(
        "The telegram: {} bytes, {total:.3} bits by the network's chances \
         ({:.3} a byte)",
        msg.len(),
        total / msg.len() as f64
    );
    Ok(())
}

fn shown(b: u8) -> String {
    match b {
        b' ' => "space".to_string(),
        b'\n' => "\\n".to_string(),
        33..=126 => (b as char).to_string(),
        _ => format!("{b}"),
    }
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
    let steps = num(flag("--steps"), "--steps", 60000.0)? as usize;
    let rate = num(flag("--rate"), "--rate", 0.5)? as f32;
    let seed = num(flag("--seed"), "--seed", SEED as f64)? as u64;
    let known = num(flag("--known"), "--known", 8.0)? as usize;
    let hidden = num(flag("--hidden"), "--hidden", 256.0)? as usize;
    let first = flag("--first");
    let first = match first {
        None => None,
        Some(f) => Some(num(Some(f), "--first", 0.0)? as usize),
    };
    let save = flag("--save");
    let load = flag("--load");
    let vs = flag("--against");
    let showf = flag("--show");
    let toyf = a.iter().position(|x| *x == "--toy").map(|i| a.remove(i));
    let capitals = a
        .iter()
        .position(|x| *x == "--capitals")
        .map(|i| a.remove(i));
    let usage = "usage: taar train --toy [--rate R] [--steps N], taar train \
                 [--steps N] [--rate R] [--seed S] [--known K] [--hidden H] \
                 [--first BYTES] [--capitals] [--save OUT] TEXT, taar train --load NET \
                 --against K TEXT, or taar train --load NET --show MESSAGE";
    if toyf.is_some() {
        if !a.is_empty() {
            return Err(usage.to_string());
        }
        let s = if args.iter().any(|x| x == "--steps") {
            steps
        } else {
            5
        };
        let r = if args.iter().any(|x| x == "--rate") {
            rate
        } else {
            1.0
        };
        toy(r, s.min(1000));
        return Ok(());
    }
    if let Some(l) = load {
        let (net, _, _) = load_file(&l)?;
        return match (vs, showf, a.as_slice()) {
            (Some(k), None, [t]) => {
                against(&net, num(Some(k), "--against", 0.0)? as usize, t)
            }
            (None, Some(m), []) => show(&net, &m),
            _ => Err(usage.to_string()),
        };
    }
    let [path] = a.as_slice() else {
        return Err(usage.to_string());
    };
    if steps == 0 || known == 0 || known > 64 || hidden == 0 || hidden > 4096 {
        return Err("--steps, --known and --hidden must be at least 1 \
                    (--known at most 64, --hidden at most 4096)"
            .to_string());
    }
    let ask = Ask {
        recipe: Recipe {
            steps,
            batch: 256,
            rate,
            seed,
        },
        known,
        width: 16,
        hidden,
        first,
        capitals: capitals.is_some(),
        save,
    };
    run(&ask, path)
}

fn load_file(path: &str) -> Result<(Net, u64, u64), String> {
    load(&read(path)?).map_err(|e| format!("{path}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exp_and_tanh_match_the_library_closely() {
        for i in -400..=400 {
            let x = i as f32 / 20.0;
            let (a, b) = (exp(x), x.exp());
            assert!((a - b).abs() <= 2e-6 * b, "exp {x}: {a} {b}");
            assert!((tanh(x) - x.tanh()).abs() < 1e-6, "tanh {x}");
        }
        assert_eq!(exp(0.0), 1.0);
        assert!((exp(1.0) - std::f32::consts::E).abs() < 1e-6);
    }

    #[test]
    fn the_toy_is_worked_as_the_chapter_works_it() {
        let mut s = [0.0f32; 3];
        let w: Vec<f32> = TOY.concat();
        weighted_sums(&[1.0, 0.0], &w, &mut s, 2);
        assert_eq!(s, [1.0, 0.0, -1.0]);
        shares(&mut s);
        let r: Vec<f32> = s.iter().map(|x| (x * 1000.0).round()).collect();
        assert_eq!(r, [665.0, 245.0, 90.0]);
        let mut w6 = [0.0f32; 6];
        w6.copy_from_slice(&w);
        let mut costs = Vec::new();
        for _ in 0..6 {
            costs.push((toy_step(&mut w6, 1.0) * 1000.0).round() as i32);
        }
        assert_eq!(costs, [919, 859, 823, 800, 786, 776]);
    }

    /// The slopes the way back finds are the slopes a nudge measures.
    #[test]
    fn every_slope_agrees_with_a_nudge() {
        let text: Vec<u8> =
            b"THE TELEGRAM CAME AT TEN. THEN THE OTHER ONE.".to_vec();
        let net = Net::new(3, 2, 5, 7);
        let at: Vec<usize> = (3..text.len()).collect();
        let back = net.sideways_weights();
        let mut g = vec![0.0f32; net.size()];
        net.pass(&text, &at, &back, Some(&mut g), &|a, d| came(&text, a, d));
        let mut r = Seeded::new(1);
        let used = text[..text.len() - 1].iter().map(|&b| b as usize);
        let mut probe: Vec<usize> = used.map(|b| b * 2).collect();
        probe.extend(
            (0..30).map(|_| BYTES * 2 + r.below(net.size() - BYTES * 2)),
        );
        for i in probe {
            let mut up = Net::new(3, 2, 5, 7);
            let mut down = Net::new(3, 2, 5, 7);
            let h = 1e-2;
            up.p[i] += h;
            down.p[i] -= h;
            let none = Vec::new();
            let r = |a: &[usize], d: &mut [f32]| came(&text, a, d);
            let c = (up.pass(&text, &at, &none, None, &r)
                - down.pass(&text, &at, &none, None, &r))
                / (2.0 * h as f64);
            let d = (c - g[i] as f64).abs();
            assert!(
                d < 2e-3 * (1.0 + c.abs()),
                "param {i}: nudge {c}, way back {}",
                g[i]
            );
        }
    }

    #[test]
    fn a_step_is_the_same_on_one_thread_and_four() {
        let text: Vec<u8> = b"MANY HAPPY RETURNS OF THE DAY STOP ".repeat(20);
        let at: Vec<usize> = (8..8 + 64).collect();
        let mut a = Net::new(8, 4, 16, SEED);
        let mut b = Net::new(8, 4, 16, SEED);
        let la = step(&mut a, &text, &at, 0.5, 1);
        let lb = step(&mut b, &text, &at, 0.5, 4);
        assert_eq!(la.to_bits(), lb.to_bits());
        assert!(
            a.p.iter()
                .zip(&b.p)
                .all(|(x, y)| x.to_bits() == y.to_bits())
        );
    }

    #[test]
    fn a_saved_network_reads_back_the_same() {
        let net = Net::new(8, 16, 32, 5);
        let r = Recipe {
            steps: 10,
            batch: 4,
            rate: 0.5,
            seed: 5,
        };
        let (back, seed, steps) = load(&save(&net, &r)).unwrap();
        assert_eq!((seed, steps, back.hidden), (5, 10, 32));
        assert_eq!(back.p, net.p);
        assert!(load(b"taarN").is_err());
    }

    #[test]
    fn steps_downhill_lower_the_cost() {
        let text: Vec<u8> = b"STOP SHOP STOP SHOP STOP STOP SHOP ".repeat(8);
        let mut net = Net::new(4, 4, 16, SEED);
        let at: Vec<usize> = (4..text.len()).collect();
        let first = bits(&net, &text, &at, 2);
        for _ in 0..50 {
            step(&mut net, &text, &at, 0.5, 2);
        }
        assert!(bits(&net, &text, &at, 2) < 0.5 * first);
    }
}
