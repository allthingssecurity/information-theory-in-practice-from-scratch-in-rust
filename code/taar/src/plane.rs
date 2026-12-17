//! The information plane (chapter 15): a small network learns a yes/no
//! rule on every pattern of 12 lamps, and at chosen epochs each hidden
//! layer is read in bins, so that chapter 15's two-way table can say how
//! much it tells about the pattern, I(X;T), and about the answer, I(T;Y).
//! The setting follows Shwartz-Ziv and Tishby (2017, §3.1 and §3.2): 12
//! yes/no inputs, all 4,096 patterns, layers 12-10-7-5-4-3-2, 30 equal bins;
//! the rule is the book's own.
//!
//!   taar plane [--act tanh|relu] [--bins B] [--epochs E] [--rate R]
//!              [--seed S]

use std::collections::BTreeMap;

use crate::mi::{Pairs, info};
use crate::net::{SEED, Seeded, exp, tanh};

/// The lamps: 12 in a ring, each on or off.
pub const LAMPS: usize = 12;
/// Every pattern of the 12 lamps: 2^12.
pub const PATTERNS: usize = 1 << LAMPS;
/// The widths, inputs first, the 2 scores (no and yes) last.
pub const WIDTHS: [usize; 7] = [12, 10, 7, 5, 4, 3, 2];
/// The hidden layers measured: 1 to 5.
pub const HIDDEN: usize = WIDTHS.len() - 2;

/// The rule: yes (1) when at least 3 pairs of neighbouring lamps are both
/// on (lamp 12's neighbours are lamps 11 and 1).
pub fn rule(x: usize) -> usize {
    let on = |i: usize| (x >> (i % LAMPS)) & 1;
    let pairs: usize = (0..LAMPS).map(|i| on(i) & on(i + 1)).sum();
    (pairs >= 3) as usize
}

/// How a hidden number is squashed.
#[derive(Clone, Copy, PartialEq)]
pub enum Act {
    /// between -1 and 1 (chapter 9)
    Tanh,
    /// negatives to 0, the rest kept
    Relu,
}

/// The network: for each layer, its weights (one row of outputs for each
/// input) and its biases.
pub struct Mlp {
    pub w: Vec<Vec<f32>>,
    pub b: Vec<Vec<f32>>,
    pub act: Act,
}

impl Mlp {
    /// Weights between -a and a with a = √(3 / inputs), as in chapter 9;
    /// biases 0.
    pub fn new(act: Act, seed: u64) -> Mlp {
        let mut r = Seeded::new(seed);
        let (mut w, mut b) = (Vec::new(), Vec::new());
        for l in WIDTHS.windows(2) {
            let a = (3.0 / l[0] as f32).sqrt();
            w.push((0..l[0] * l[1]).map(|_| a * r.between()).collect());
            b.push(vec![0.0; l[1]]);
        }
        Mlp { w, b, act }
    }

    pub fn size(&self) -> usize {
        self.w.iter().chain(&self.b).map(Vec::len).sum()
    }

    /// Every layer's numbers for one pattern, the 12 lamps (0 or 1) first
    /// and the 2 scores last.
    pub fn forward(&self, x: usize) -> Vec<Vec<f32>> {
        let lamps = (0..LAMPS).map(|i| ((x >> i) & 1) as f32).collect();
        let mut out: Vec<Vec<f32>> = vec![lamps];
        for (l, (w, b)) in self.w.iter().zip(&self.b).enumerate() {
            let mut y = b.clone();
            for (&a, row) in out[l].iter().zip(w.chunks_exact(y.len())) {
                y.iter_mut().zip(row).for_each(|(y, w)| *y += a * w);
            }
            if l + 1 < self.w.len() {
                for v in &mut y {
                    *v = match self.act {
                        Act::Tanh => tanh(*v),
                        Act::Relu => v.max(0.0),
                    };
                }
            }
            out.push(y);
        }
        out
    }
}

/// The chance the network gives the right answer, from its two scores.
fn right(scores: &[f32], y: usize) -> f32 {
    let m = scores[0].max(scores[1]);
    let e = [exp(scores[0] - m), exp(scores[1] - m)];
    e[y] / (e[0] + e[1])
}

/// One step downhill on a batch of patterns (chapter 9's rule: a score's
/// slope is its share less 1 for the right answer; blame passed back
/// through each layer). Through tanh the blame is multiplied by 1 - t²;
/// through ReLU by 1 where the number was above 0, else by 0.
pub fn step(net: &mut Mlp, batch: &[usize], rate: f32) {
    let mut gw: Vec<Vec<f32>> =
        net.w.iter().map(|w| vec![0.0; w.len()]).collect();
    let mut gb: Vec<Vec<f32>> =
        net.b.iter().map(|b| vec![0.0; b.len()]).collect();
    let last = net.w.len() - 1;
    for &x in batch {
        let acts = net.forward(x);
        let y = rule(x);
        let p = right(&acts[last + 1], y);
        let mut d = vec![1.0 - p; 2]; // the other score's share is 1 - p
        d[y] = p - 1.0; // the right one's: its share, p, less 1
        for l in (0..=last).rev() {
            let n_out = d.len();
            gb[l].iter_mut().zip(&d).for_each(|(g, d)| *g += d);
            let mut back = vec![0.0; acts[l].len()];
            for (i, &a) in acts[l].iter().enumerate() {
                let row = &net.w[l][i * n_out..(i + 1) * n_out];
                let grow = &mut gw[l][i * n_out..(i + 1) * n_out];
                for j in 0..n_out {
                    grow[j] += a * d[j];
                    back[i] += row[j] * d[j];
                }
                if l > 0 {
                    back[i] *= match net.act {
                        Act::Tanh => 1.0 - a * a,
                        Act::Relu => (a > 0.0) as u8 as f32,
                    };
                }
            }
            d = back;
        }
    }
    let scale = rate / batch.len() as f32;
    for l in 0..net.w.len() {
        net.w[l]
            .iter_mut()
            .zip(&gw[l])
            .for_each(|(v, g)| *v -= scale * g);
        net.b[l]
            .iter_mut()
            .zip(&gb[l])
            .for_each(|(v, g)| *v -= scale * g);
    }
}

/// The epochs at which the layers are read: 0, then 1, 2, 3, 5 and 7
/// times 1, 10, 100, ... up to `last`, and `last`.
pub fn marks(last: usize) -> Vec<usize> {
    let mut m = vec![0];
    let mut ten = 1;
    while ten <= last {
        m.extend(
            [1, 2, 3, 5, 7]
                .map(|f| f * ten)
                .iter()
                .filter(|&&e| e <= last),
        );
        ten *= 10;
    }
    if m.last() != Some(&last) {
        m.push(last);
    }
    m
}

/// Each hidden number read in `bins` equal bins between `lo` and `hi`.
pub fn binned(v: &[f32], bins: usize, lo: f32, hi: f32) -> Vec<u32> {
    let top = bins as i64 - 1;
    let bin = |a: f32| ((a - lo) / (hi - lo) * bins as f32).floor() as i64;
    v.iter().map(|&a| bin(a).clamp(0, top) as u32).collect()
}

/// I(X;T) and I(T;Y) for one layer, its numbers already read as `keys`,
/// one key a pattern, every pattern once (so each has the same share).
pub fn plane_point(keys: &[Vec<u32>]) -> (f64, f64) {
    let mut ids: BTreeMap<&[u32], u32> = BTreeMap::new();
    let mut xt = Pairs::new();
    let mut ty = Pairs::new();
    for (x, k) in keys.iter().enumerate() {
        let next = ids.len() as u32;
        let t = *ids.entry(k).or_insert(next);
        *xt.entry((x as u32, t)).or_default() += 1;
        *ty.entry((t, rule(x) as u32)).or_default() += 1;
    }
    (info(&xt).mutual(), info(&ty).mutual())
}

/// What a run is told.
pub struct Recipe {
    pub act: Act,
    pub bins: usize,
    pub epochs: usize,
    pub rate: f32,
    pub seed: u64,
}

/// Patterns in a batch.
pub const BATCH: usize = 256;

pub fn run(k: &Recipe) {
    let mut net = Mlp::new(k.act, k.seed);
    let mut r = Seeded::new(k.seed ^ 0x6c61_6d70); // "lamp"
    let mut all: Vec<usize> = (0..PATTERNS).collect();
    for i in (1..PATTERNS).rev() {
        all.swap(i, r.below(i + 1));
    }
    let cut = PATTERNS * 85 / 100;
    let (mut train, test) = (all[..cut].to_vec(), all[cut..].to_vec());
    let yes = (0..PATTERNS).filter(|&x| rule(x) == 1).count();
    let act = match k.act {
        Act::Tanh => "tanh",
        Act::Relu => "ReLU",
    };
    println!(
        "lamps: {LAMPS} in a ring, each on or off: {PATTERNS} patterns; the \
         rule says yes when at least 3 pairs of neighbours are both on \
         ({yes} of {PATTERNS})"
    );
    println!(
        "network: {LAMPS} inputs, hidden layers of 10, 7, 5, 4 and 3 \
         squashed by {act}, 2 scores: {} parameters",
        net.size()
    );
    println!(
        "recipe: {} epochs over {} training patterns (85%) in batches of \
         {BATCH}, learning rate {}, seed {}; held-out: the other {}",
        k.epochs,
        train.len(),
        k.rate,
        k.seed,
        test.len()
    );
    // train, keeping every hidden number of every pattern at each mark
    let mut kept: Vec<(usize, f64, Vec<Vec<f32>>)> = Vec::new();
    let mut done = 0;
    for m in marks(k.epochs) {
        while done < m {
            for i in (1..train.len()).rev() {
                train.swap(i, r.below(i + 1));
            }
            for b in train.chunks(BATCH) {
                step(&mut net, b, k.rate);
            }
            done += 1;
        }
        let out: Vec<Vec<Vec<f32>>> =
            (0..PATTERNS).map(|x| net.forward(x)).collect();
        let held: f64 = (test.iter())
            .map(|&x| {
                -(right(&out[x][WIDTHS.len() - 1], rule(x)) as f64).log2()
            })
            .sum::<f64>()
            / test.len() as f64;
        let layers = (1..=HIDDEN)
            .map(|l| out.iter().flat_map(|o| o[l].clone()).collect())
            .collect();
        kept.push((m, held, layers));
    }
    let (lo, hi) = match k.act {
        Act::Tanh => (-1.0, 1.0),
        Act::Relu => {
            let top = (kept.iter())
                .flat_map(|(_, _, ls)| ls.iter().flatten())
                .fold(0.0f32, |a, &b| a.max(b));
            (0.0, top)
        }
    };
    println!(
        "reading: each hidden number in {} equal bins between {lo} and {hi}{}",
        k.bins,
        if k.act == Act::Relu {
            " (0 and the largest number any hidden layer gave at any epoch read)"
        } else {
            ""
        }
    );
    println!(
        "H(X) = 12 bits (every pattern once); H(Y) = 0.991 bits (the rule)"
    );
    println!(
        "  epoch  held-out    I(X;T), layers 1 to 5 (bits)     I(T;Y), \
         layers 1 to 5 (bits)"
    );
    let mut exact_low = [f64::MAX; HIDDEN];
    let mut exact_last = [0.0; HIDDEN];
    let mut last = Vec::new();
    for (m, held, layers) in &kept {
        let mut a = String::new();
        let mut b = String::new();
        last.clear();
        for (l, v) in layers.iter().enumerate() {
            let w = WIDTHS[l + 1];
            let keys: Vec<Vec<u32>> = v
                .chunks_exact(w)
                .map(|t| binned(t, k.bins, lo, hi))
                .collect();
            let (ixt, ity) = plane_point(&keys);
            a += &format!(" {ixt:5.2}");
            b += &format!(" {ity:5.3}");
            last.push(ixt);
            let exact: Vec<Vec<u32>> = (v.chunks_exact(w))
                .map(|t| t.iter().map(|f| f.to_bits()).collect())
                .collect();
            exact_last[l] = plane_point(&exact).0;
            exact_low[l] = exact_low[l].min(exact_last[l]);
        }
        println!("  {m:5}  {held:.3} bits {a}   {b}");
    }
    let said = |v: &[f64]| {
        v.iter()
            .map(|v| format!("{v:.2}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    println!(
        "every binary digit, no bins: I(X;T) at epoch {}, layers 1 to 5: {} \
         bits; the lowest at any epoch read: {} bits",
        k.epochs,
        said(&exact_last),
        said(&exact_low)
    );
    println!(
        "Mitali's slip: I(X;T) of layer 5 at epoch {}: {:.2} bits in {} \
         bins ({act}); {:.2} with every binary digit; held-out {:.3} bits a \
         pattern",
        k.epochs,
        last[HIDDEN - 1],
        k.bins,
        exact_last[HIDDEN - 1],
        kept.last().map_or(0.0, |k| k.1)
    );
}

pub fn main(args: &[String]) -> Result<(), String> {
    let mut k = Recipe {
        act: Act::Tanh,
        bins: 30,
        epochs: 3000,
        rate: 0.1,
        seed: SEED,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let v = it.next().ok_or(format!("{a} needs a value"))?;
        let num = || v.parse::<f64>().map_err(|_| format!("{a}: {v}?"));
        match a.as_str() {
            "--act" => {
                k.act = match v.as_str() {
                    "tanh" => Act::Tanh,
                    "relu" => Act::Relu,
                    _ => return Err("--act is tanh or relu".into()),
                }
            }
            "--bins" => k.bins = num()?.max(1.0) as usize,
            "--epochs" => k.epochs = num()? as usize,
            "--rate" => k.rate = num()? as f32,
            "--seed" => k.seed = num()? as u64,
            _ => {
                return Err("usage: taar plane [--act tanh|relu] [--bins B] \
                            [--epochs E] [--rate R] [--seed S]"
                    .into());
            }
        }
    }
    run(&k);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rule() {
        assert_eq!(rule(0), 0);
        assert_eq!(rule(0b111), 0); // lamps 1 to 3: 2 pairs
        assert_eq!(rule(0b1111), 1); // lamps 1 to 4: 3 pairs
        assert_eq!(rule(0b1000_0000_0011), 0); // 12, 1, 2: 2 pairs
        assert_eq!(rule(0b1100_0000_0011), 1); // 11, 12, 1, 2: 3 pairs
        let yes = (0..PATTERNS).filter(|&x| rule(x) == 1).count();
        assert_eq!(yes, 2280);
    }

    #[test]
    fn a_layer_that_keeps_everything_or_nothing() {
        // every pattern its own key: I(X;T) = 12 bits, I(T;Y) = H(Y)
        let keys: Vec<Vec<u32>> =
            (0..PATTERNS).map(|x| vec![x as u32]).collect();
        let (ixt, ity) = plane_point(&keys);
        assert!((ixt - 12.0).abs() < 1e-9);
        assert!((ity - 0.9906).abs() < 1e-3);
        // one key for all: nothing
        let (ixt, ity) = plane_point(&vec![vec![0u32]; PATTERNS]);
        assert!(ixt.abs() < 1e-9 && ity.abs() < 1e-9);
    }

    #[test]
    fn bins_and_marks() {
        assert_eq!(
            binned(&[-1.0, 0.0, 0.999, 1.0], 30, -1.0, 1.0),
            [0, 15, 29, 29]
        );
        assert_eq!(marks(100), [0, 1, 2, 3, 5, 7, 10, 20, 30, 50, 70, 100]);
    }

    #[test]
    fn it_learns() {
        let mut net = Mlp::new(Act::Tanh, SEED);
        let all: Vec<usize> = (0..PATTERNS).collect();
        let cost = |n: &Mlp| -> f64 {
            all.iter()
                .map(|&x| -(right(&n.forward(x)[6], rule(x)) as f64).log2())
                .sum::<f64>()
                / PATTERNS as f64
        };
        let before = cost(&net);
        for _ in 0..30 {
            for b in all.chunks(BATCH) {
                step(&mut net, b, 0.1);
            }
        }
        assert!(cost(&net) < before);
    }
}
