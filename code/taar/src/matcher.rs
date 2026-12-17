//! The album matcher (chapter 15): pairs are cut into albums of N; for
//! each item on one side the matcher gives its N candidates scores, the
//! scores become shares, and the cost is the surprise of the right
//! partner (InfoNCE, van den Oord, Li and Vinyals 2018, §2.3). Whatever
//! the matcher, log₂ N minus that cost is a number of bits the pairs are
//! shown to share, and it can never be more than log₂ N.
//!
//!   taar match [--album N] [--epochs E] [--rate R] [--seed S] PAIRS.tsv
//!       a matcher that gives each word on each side 16 learned numbers,
//!       trained on albums of N (8 if not given), then measured on albums
//!       of 2, 4, ... up to the number of pairs
//!   taar match --bytes TEXT
//!       chapter 3's counts of a byte and the byte after, read on TEXT's
//!       first 90%, as the matcher; measured on the held-out 10%

use crate::data::split_point;
use crate::kl::{name, read};
use crate::net::{SEED, Seeded, shares};

/// Numbers a word: each word on each side is a list of this many.
pub const WIDTH: usize = 16;

/// The matcher: `left[i]` and `right[i]` are pair i's two words' numbers.
pub struct Matcher {
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

impl Matcher {
    /// Every number drawn between -0.5 and 0.5 from the seed, as chapter
    /// 9's embeddings were.
    pub fn new(pairs: usize, seed: u64) -> Matcher {
        let mut r = Seeded::new(seed);
        let left = (0..pairs * WIDTH).map(|_| 0.5 * r.between()).collect();
        let right = (0..pairs * WIDTH).map(|_| 0.5 * r.between()).collect();
        Matcher { left, right }
    }

    /// Pair i's left word against pair j's right word: the sum of the
    /// products of their numbers, a weighted sum (chapter 9).
    fn score(&self, i: usize, j: usize) -> f32 {
        let a = &self.left[i * WIDTH..(i + 1) * WIDTH];
        let b = &self.right[j * WIDTH..(j + 1) * WIDTH];
        a.iter().zip(b).map(|(x, y)| x * y).sum()
    }
}

/// The slopes of every number of the matcher, one list a side.
type Slopes<'a> = (&'a mut [f32], &'a mut [f32]);

/// One album of pairs (their numbers in the list). Row i holds left word
/// i's scores for every right word of the album, turned into shares
/// (chapter 9's softmax); the row costs the surprise of its own partner,
/// in bits. With `slopes`, each score's slope, its share less 1 for the
/// partner (chapter 9's rule), is passed to the two words' numbers.
pub fn album(m: &Matcher, at: &[usize], slopes: Option<Slopes>) -> f64 {
    let n = at.len();
    let mut s: Vec<f32> = (at.iter())
        .flat_map(|&i| at.iter().map(move |&j| m.score(i, j)))
        .collect();
    let mut bits = 0.0;
    for (r, row) in s.chunks_exact_mut(n).enumerate() {
        shares(row);
        bits -= (row[r] as f64).log2();
        row[r] -= 1.0; // each score's slope: its share, less 1 if right
    }
    let Some((gl, gr)) = slopes else { return bits };
    for (r, &i) in at.iter().enumerate() {
        for (c, &j) in at.iter().enumerate() {
            let d = s[r * n + c];
            for k in 0..WIDTH {
                gl[i * WIDTH + k] += d * m.right[j * WIDTH + k];
                gr[j * WIDTH + k] += d * m.left[i * WIDTH + k];
            }
        }
    }
    bits
}

/// The pairs' numbers 0 to n - 1 in a new order from `r`.
fn shuffle(order: &mut [usize], r: &mut Seeded) {
    for i in (1..order.len()).rev() {
        order.swap(i, r.below(i + 1));
    }
}

/// The cost a row, in bits, on albums of `n`: the pairs are shuffled
/// `rounds` times from a fixed seed and cut into albums of n each time;
/// every row of every album counts once.
pub fn cost(m: &Matcher, pairs: usize, n: usize, rounds: usize) -> f64 {
    let mut r = Seeded::new(SEED ^ 0x0061_6c62_756d); // "album"
    let mut order: Vec<usize> = (0..pairs).collect();
    let (mut bits, mut rows) = (0.0, 0);
    for _ in 0..rounds {
        shuffle(&mut order, &mut r);
        for at in order.chunks_exact(n) {
            bits += album(m, at, None);
            rows += n;
        }
    }
    bits / rows as f64
}

/// What a training run is told.
pub struct Recipe {
    pub album: usize,
    pub epochs: usize,
    pub rate: f32,
    pub seed: u64,
}

/// One epoch: the pairs shuffled and cut into albums of `album`, one step
/// downhill an album, every number moved by rate / album times its slope.
pub fn epoch(m: &mut Matcher, pairs: usize, k: &Recipe, r: &mut Seeded) {
    let mut order: Vec<usize> = (0..pairs).collect();
    shuffle(&mut order, r);
    for at in order.chunks_exact(k.album) {
        let mut gl = vec![0.0; m.left.len()];
        let mut gr = vec![0.0; m.right.len()];
        album(m, at, Some((&mut gl, &mut gr)));
        let scale = k.rate / k.album as f32;
        m.left
            .iter_mut()
            .zip(&gl)
            .for_each(|(v, g)| *v -= scale * g);
        m.right
            .iter_mut()
            .zip(&gr)
            .for_each(|(v, g)| *v -= scale * g);
    }
}

/// The album sizes measured: 2, 4, 8, ... up to `pairs`.
fn sizes(pairs: usize) -> Vec<usize> {
    std::iter::successors(Some(2), |n| Some(n * 2))
        .take_while(|&n| n <= pairs)
        .collect()
}

/// Rounds of shuffling when measuring.
const ROUNDS: usize = 8;

fn words(path: &str, k: Recipe) -> Result<(), String> {
    let text = String::from_utf8(read(path)?)
        .map_err(|_| format!("{path}: not UTF-8 text"))?;
    let pairs: Vec<(&str, &str)> = (text.lines())
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split_once('\t').ok_or(format!("{path}: no tab: {l:?}")))
        .collect::<Result<_, _>>()?;
    let n = pairs.len();
    if k.album < 2 || k.album > n {
        return Err(format!("--album must be from 2 to {n}"));
    }
    let big = *sizes(n).last().ok_or(format!("{path}: too few pairs"))?;
    println!("pairs: {path}, {n} pairs, an English word and a Hindi word");
    println!(
        "matcher: {WIDTH} numbers for every word, {} parameters; a pair's \
         score: the sum of the products of its two words' numbers",
        2 * n * WIDTH
    );
    println!(
        "recipe: {} epochs, each the {n} pairs shuffled and cut into albums \
         of {} ({} steps), learning rate {}, seed {}",
        k.epochs,
        k.album,
        n / k.album,
        k.rate,
        k.seed
    );
    println!(
        "measured on albums of N: the pairs shuffled {ROUNDS} times, cut \
         into albums of N each time"
    );
    println!(
        "  epoch   loss, albums of {:<3}   shown, albums of {:<3}   shown, \
         albums of {big}",
        k.album, k.album
    );
    let mut m = Matcher::new(n, k.seed);
    let mut r = Seeded::new(k.seed ^ 0x7461_6172); // "taar"
    let every = (k.epochs / 10).max(1);
    for e in 0..=k.epochs {
        if e % every == 0 || e == k.epochs {
            let l = cost(&m, n, k.album, ROUNDS);
            let lb = cost(&m, n, big, ROUNDS);
            let la = (k.album as f64).log2();
            println!(
                "  {e:5}   {l:6.3} bits            {:+6.3} bits            \
                 {:+6.3} bits",
                la - l,
                (big as f64).log2() - lb
            );
        }
        if e < k.epochs {
            epoch(&mut m, n, &k, &mut r);
        }
    }
    println!("the matcher after {} epochs, on albums of N:", k.epochs);
    println!("      N   log₂ N   loss L        shown: log₂ N - L");
    let mut last = 0.0;
    for s in sizes(n) {
        let l = cost(&m, n, s, ROUNDS);
        last = (s as f64).log2() - l;
        println!(
            "  {s:5}   {:6.3}   {l:6.3} bits   {last:6.3} bits",
            (s as f64).log2()
        );
    }
    println!(
        "Mitali's slip: {last:.3} bits shown on albums of {big} (log₂ N - L, \
         InfoNCE), {}, {n} pairs, trained on albums of {}; the ceiling log₂ \
         {big} = {:.3}",
        name(path),
        k.album,
        (big as f64).log2()
    );
    Ok(())
}

/// `taar match --bytes TEXT`: the counts as a matcher, on held-out albums.
fn bytes(path: &str) -> Result<(), String> {
    let text = read(path)?;
    let split = split_point(&text);
    if split < 2 || text.len() < split + 2 {
        return Err(format!("{path}: too short"));
    }
    let mut pair = vec![0u64; 256 * 256];
    let mut row = [0u64; 256];
    let mut col = [0u64; 256];
    for w in text[..split].windows(2) {
        pair[w[0] as usize * 256 + w[1] as usize] += 1;
        row[w[0] as usize] += 1;
        col[w[1] as usize] += 1;
    }
    let total: u64 = col.iter().sum();
    // the score of "y after x": log₂ of y's share in x's row over y's share
    // of the whole text, each count plus 1, so that no share is 0
    let mut score = vec![0f32; 256 * 256];
    for x in 0..256 {
        for y in 0..256 {
            let given = (pair[x * 256 + y] + 1) as f64 / (row[x] + 256) as f64;
            let alone = (col[y] + 1) as f64 / (total + 256) as f64;
            score[x * 256 + y] = (given / alone).log2() as f32;
        }
    }
    let at: Vec<usize> = (split..text.len()).collect();
    println!(
        "text: {path}; the counts: the first {split} bytes; the albums: the \
         held-out {} pairs of a byte and the byte after",
        at.len()
    );
    println!(
        "the matcher's score for (before, after): log₂ of after's share in \
         before's row over its share of the whole text, each count plus 1"
    );
    println!("      N   log₂ N   loss L        shown: log₂ N - L");
    let ln2 = std::f32::consts::LN_2;
    let mut r = Seeded::new(SEED ^ 0x0061_6c62_756d);
    let mut order: Vec<usize> = (0..at.len()).collect();
    let mut last = 0.0;
    for n in sizes(256) {
        shuffle(&mut order, &mut r);
        let (mut bits, mut rows) = (0.0, 0);
        for album in order.chunks_exact(n) {
            for (k, &i) in album.iter().enumerate() {
                let x = text[at[i] - 1] as usize;
                let mut row: Vec<f32> = (album.iter())
                    .map(|&j| score[x * 256 + text[at[j]] as usize] * ln2)
                    .collect(); // in nats, so that softmax's e gives 2^score
                shares(&mut row);
                bits -= (row[k] as f64).log2();
                rows += 1;
            }
        }
        let l = bits / rows as f64;
        last = (n as f64).log2() - l;
        println!(
            "  {n:5}   {:6.3}   {l:6.3} bits   {last:6.3} bits",
            (n as f64).log2()
        );
    }
    println!(
        "Mitali's slip: {last:.3} bits shown on albums of 256 (log₂ N - L, \
         InfoNCE), {} held-out, {} pairs; the ceiling log₂ 256 = 8",
        name(path),
        at.len()
    );
    Ok(())
}

pub fn main(args: &[String]) -> Result<(), String> {
    let mut k = Recipe {
        album: 8,
        epochs: 300,
        rate: 1.0,
        seed: SEED,
    };
    let (mut by, mut files) = (false, Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |f: &str| {
            it.next()
                .and_then(|v| v.parse::<f64>().ok())
                .ok_or(format!("{f} needs a number"))
        };
        match a.as_str() {
            "--bytes" => by = true,
            "--album" => k.album = val(a)? as usize,
            "--epochs" => k.epochs = val(a)? as usize,
            "--rate" => k.rate = val(a)? as f32,
            "--seed" => k.seed = val(a)? as u64,
            f if f.starts_with("--") => return Err(format!("no flag {f}")),
            f => files.push(f.to_string()),
        }
    }
    match (by, &files[..]) {
        (true, [path]) => bytes(path),
        (false, [path]) => words(path, k),
        _ => Err("usage: taar match [--album N] [--epochs E] [--rate R] \
                  [--seed S] PAIRS.tsv | taar match --bytes TEXT"
            .into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_album_by_hand() {
        // two pairs, one number each side (the rest 0): scores
        // [[2, 0], [0, 2]], shares e²/(e² + 1) = 0.881 on the right one
        let mut m = Matcher::new(2, 1);
        m.left.iter_mut().for_each(|v| *v = 0.0);
        m.right.iter_mut().for_each(|v| *v = 0.0);
        m.left[0] = 2.0;
        m.right[0] = 1.0;
        m.left[WIDTH + 1] = 2.0;
        m.right[WIDTH + 1] = 1.0;
        let bits = album(&m, &[0, 1], None);
        let one = (1.0 / (1.0 + (-2.0f64).exp())).log2();
        assert!((bits + 2.0 * one).abs() < 1e-5);
        // never more than log₂ N shown: the cost is never below 0
        assert!(bits >= 0.0);
    }

    #[test]
    fn untrained_shows_about_nothing_and_training_helps() {
        let n = 16;
        let mut m = Matcher::new(n, SEED);
        let before = cost(&m, n, 8, 4);
        assert!((before - 3.0).abs() < 0.5);
        let k = Recipe {
            album: 4,
            epochs: 200,
            rate: 1.0,
            seed: SEED,
        };
        let mut r = Seeded::new(1);
        for _ in 0..k.epochs {
            epoch(&mut m, n, &k, &mut r);
        }
        let after = cost(&m, n, 8, 4);
        assert!((0.0..0.5).contains(&after));
    }

    #[test]
    fn slopes_agree_with_nudges() {
        let n = 4;
        let m = Matcher::new(n, 7);
        let at = [0, 1, 2, 3];
        let mut gl = vec![0.0; n * WIDTH];
        let mut gr = vec![0.0; n * WIDTH];
        album(&m, &at, Some((&mut gl, &mut gr)));
        // the slopes are for the cost in nats; nudge a few numbers
        for &k in &[0, 5, WIDTH + 3, 3 * WIDTH + 15] {
            let mut up = Matcher::new(n, 7);
            up.left[k] += 1e-2;
            let mut down = Matcher::new(n, 7);
            down.left[k] -= 1e-2;
            let ln2 = std::f64::consts::LN_2;
            let slope =
                (album(&up, &at, None) - album(&down, &at, None)) * ln2 / 2e-2;
            assert!((slope - gl[k] as f64).abs() < 2e-2, "{slope} {}", gl[k]);
        }
    }
}
