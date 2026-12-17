//! The temperature dial (chapter 12): a model's chances used the other
//! way round. Chapters 9 and 10 asked the model how likely a byte was;
//! here the model's chances choose the next byte, by a seeded draw, and the
//! byte joins the text the next guess sees. The dial divides the scores
//! before softmax, the cuts throw away the unlikely tail, and a watermark
//! nudges a "green" half of the bytes that a counter can find again.
//!
//!   taar sample --net NET [--temp T | --greedy] [--top-k K] [--top-p P]
//!               [--green D] [--key KEY] [--seed S] [--bytes N] [--show]
//!               [--save OUT] [START]
//!        N bytes drawn from the network's chances after START (or after
//!        line ends, as at a new paragraph); each step's entropy, and the
//!        text's bits a byte by the model's own undialled chances
//!   taar sample --counts K BOOK [the same options] [START]
//!        the same with chapter 6's counts (K bytes known), read on BOOK's
//!        first 90%, then fixed
//!   taar sample --net NET --dial TEXT [START]   temperatures side by side,
//!                                    and TEXT's last 10% for comparison
//!   taar sample --net NET --cuts TEXT [START]   top-k and top-p, on TEXT's
//!                                    last 10% and in samples
//!   taar sample --net NET --needs D TEXT   watermarked samples (nudge D)
//!                                    and TEXT's last 10%: z against length
//!   taar sample --keys TEXT          TEXT's last 10%, tested with ten keys
//!   taar sample [--key KEY] --detect FILE   green bytes counted, and z
//!   taar sample --chai               the chai stall, worked

use crate::data::split_point;
use crate::model::Adaptive;
use crate::net::{self, BYTES, Net, Seeded, shares};

/// The seed of every draw unless --seed says otherwise (chapter 9's).
pub const SEED: u64 = net::SEED;

/// The watermark's key: the number that picks each green list. The writer
/// and the counter must both have it; nobody else needs it.
pub const KEY: u64 = 19_310_811;

/// The chai stall's five drinks and their scores (research/ai-links.md).
pub const CHAI: [(&str, f32); 5] = [
    ("chai", 3.0),
    ("coffee", 1.5),
    ("lassi", 1.0),
    ("nimbu-pani", 0.5),
    ("kadha", 0.0),
];

/// Where the chances come from: chapter 9's network, or chapter 6's
/// counts. Either gives 256 scores; the counts' scores are the natural
/// logs of their chances, so that softmax gives the chances back.
pub enum Source {
    Net(Net),
    Counts(Adaptive, usize),
}

impl Source {
    /// How many bytes before the next one the model looks at.
    pub fn known(&self) -> usize {
        match self {
            Source::Net(n) => n.known,
            Source::Counts(_, k) => *k,
        }
    }

    /// The 256 scores of the byte after `before`.
    pub fn scores(&self, before: &[u8]) -> Vec<f32> {
        match self {
            Source::Net(n) => n.scores(&before[before.len() - n.known..]),
            Source::Counts(m, _) => {
                m.chances(before).iter().map(|&p| p.ln() as f32).collect()
            }
        }
    }
}

/// How the scores become the chances a byte is drawn from.
#[derive(Clone, Copy)]
pub struct Dial {
    /// The temperature; 0 means greedy: always the likeliest byte.
    pub temp: f32,
    /// Keep only the k likeliest bytes (0: keep all).
    pub top_k: usize,
    /// Keep the fewest likeliest bytes whose chances reach p (1: keep all).
    pub top_p: f32,
    /// The watermark's nudge, added to every green byte's score (0: none).
    pub green: f32,
    /// The key that picks the green lists.
    pub key: u64,
}

impl Dial {
    pub const PLAIN: Dial = Dial {
        temp: 1.0,
        top_k: 0,
        top_p: 1.0,
        green: 0.0,
        key: KEY,
    };
}

/// Scores divided by the temperature: below 1 the gaps between scores
/// grow and the likeliest byte takes more; above 1 they shrink and the
/// chances flatten.
pub fn dialled(scores: &[f32], temp: f32) -> Vec<f32> {
    scores.iter().map(|s| s / temp).collect()
}

/// The entropy of a list of chances, in bits: the average surprise of a
/// draw from them (chapter 2).
pub fn entropy(p: &[f32]) -> f64 {
    p.iter()
        .filter(|&&x| x > 0.0)
        .map(|&x| -(x as f64) * (x as f64).log2())
        .sum::<f64>()
        .max(0.0)
}

/// Keep the `k` likeliest bytes, or the fewest whose chances add to at
/// least `p`, set the rest to 0 and share the kept part out again. Returns
/// how many were kept and the chance they held together before.
pub fn cut(chances: &mut [f32], k: usize, p: f32) -> (usize, f32) {
    let mut order: Vec<usize> = (0..chances.len()).collect();
    order.sort_by(|&a, &b| chances[b].total_cmp(&chances[a]).then(a.cmp(&b)));
    let mut kept = 0;
    let mut held = 0.0;
    let most = if k == 0 { chances.len() } else { k };
    for &i in &order {
        if kept == most || (p < 1.0 && held >= p) {
            break;
        }
        held += chances[i];
        kept += 1;
    }
    for &i in &order[kept..] {
        chances[i] = 0.0;
    }
    chances.iter_mut().for_each(|x| *x /= held);
    (kept, held)
}

/// The green half of the bytes after byte `before`: the 256 bytes shuffled
/// by a draw seeded with the key and `before`, and the first 128 taken.
pub fn green_list(key: u64, before: u8) -> [bool; BYTES] {
    let mut r = Seeded::new(key ^ ((before as u64 + 1) << 32));
    let mut order: Vec<usize> = (0..BYTES).collect();
    for i in (1..BYTES).rev() {
        order.swap(i, r.below(i + 1));
    }
    let mut g = [false; BYTES];
    order[..BYTES / 2].iter().for_each(|&b| g[b] = true);
    g
}

/// One step's chances: the scores nudged (green bytes up by `green`),
/// dialled, turned into shares and cut. Returns the chances and how many
/// bytes were kept with the chance they held before the cut.
pub fn step(scores: &[f32], d: &Dial, prev: u8) -> (Vec<f32>, usize, f32) {
    let mut s = dialled(scores, if d.temp > 0.0 { d.temp } else { 1.0 });
    if d.green != 0.0 {
        let g = green_list(d.key, prev);
        for (x, on) in s.iter_mut().zip(g) {
            if on {
                *x += d.green;
            }
        }
    }
    shares(&mut s);
    let k = if d.temp > 0.0 { d.top_k } else { 1 };
    let (kept, held) = cut(&mut s, k, d.top_p);
    (s, kept, held)
}

/// A seeded draw from the chances: each byte gets whole-number marks on a
/// line of about 2^24, as chapter 10's coder gave it marks, and a number
/// drawn below the total picks the stretch it lands in.
pub fn draw(chances: &[f32], r: &mut Seeded) -> u8 {
    let marks: Vec<u64> = (chances.iter())
        .map(|&p| (p as f64 * (1u64 << 24) as f64) as u64)
        .collect();
    let total: u64 = marks.iter().sum();
    let mut at = r.draw() % total.max(1);
    for (b, &m) in marks.iter().enumerate() {
        if at < m {
            return b as u8;
        }
        at -= m;
    }
    marks.iter().rposition(|&m| m > 0).unwrap_or(0) as u8
}

/// One drawn byte and what the step knew when it drew it.
pub struct Drawn {
    pub byte: u8,
    /// The entropy of the chances it was drawn from, in bits.
    pub entropy: f64,
    /// Its chance among them.
    pub chance: f32,
    /// Its surprise by the model's own chances, undialled and uncut.
    pub bits: f64,
    /// How many bytes the cut kept, and the chance they held.
    pub kept: usize,
    pub held: f32,
}

/// `n` bytes drawn one at a time after `start`.
pub fn generate(
    src: &Source,
    d: &Dial,
    start: &[u8],
    n: usize,
    seed: u64,
) -> Vec<Drawn> {
    let mut text = vec![b'\n'; src.known()];
    text.extend_from_slice(start);
    let mut r = Seeded::new(seed);
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let s = src.scores(&text);
        let prev = *text.last().unwrap();
        let (p, kept, held) = step(&s, d, prev);
        let byte = if d.temp > 0.0 {
            draw(&p, &mut r)
        } else {
            p.iter().position(|&x| x > 0.0).unwrap_or(0) as u8
        };
        let mut plain = s.clone();
        shares(&mut plain);
        out.push(Drawn {
            byte,
            entropy: entropy(&p),
            chance: p[byte as usize],
            bits: -(plain[byte as usize] as f64).log2(),
            kept,
            held,
        });
        text.push(byte);
    }
    out
}

/// The watermark test: of the bytes after the first, how many are green
/// after the byte before them, and z = (green − n/2) / √(n/4): how many
/// spreads the count sits above what text written without the key would
/// give on average. With `once`, a pair of bytes met before is skipped,
/// green or not (the paper's remedy for repeated text).
pub fn detect(text: &[u8], key: u64, once: bool) -> (usize, usize, f64) {
    let mut met = std::collections::HashSet::new();
    let (mut green, mut n) = (0, 0);
    for i in 1..text.len() {
        if once && !met.insert((text[i - 1], text[i])) {
            continue;
        }
        n += 1;
        if green_list(key, text[i - 1])[text[i] as usize] {
            green += 1;
        }
    }
    (green, n, z_score(green, n))
}

/// z for `green` green bytes out of `n`, half expected by chance.
pub fn z_score(green: usize, n: usize) -> f64 {
    if n == 0 {
        return 0.0;
    }
    let n = n as f64;
    (green as f64 - n / 2.0) / (n / 4.0).sqrt()
}

/// Where a text starts going round in a loop: the shortest cycle that
/// repeats to the end, and the first byte of its first full turn.
pub fn loop_of(text: &[u8]) -> Option<(usize, usize)> {
    let tail = 200.min(text.len() / 2);
    let cycle = (1..=tail).find(|&c| {
        (text.len() - tail..text.len()).all(|i| text[i] == text[i - c])
    })?;
    let mut from = text.len() - tail;
    while from > cycle && text[from - 1] == text[from - 1 - cycle] {
        from -= 1;
    }
    Some((cycle, from - cycle))
}

/// The share of 8-byte pieces of a text that are new when they appear:
/// 1 for text that never repeats itself, near 0 for a loop.
pub fn fresh(text: &[u8]) -> f64 {
    let mut seen = std::collections::HashSet::new();
    let pieces = text.windows(8).collect::<Vec<_>>();
    let new = pieces.iter().filter(|w| seen.insert(**w)).count();
    new as f64 / pieces.len().max(1) as f64
}

fn shown(b: u8) -> String {
    match b {
        b' ' => "space".to_string(),
        b'\n' => "\\n".to_string(),
        33..=126 => (b as char).to_string(),
        _ => format!("{b}"),
    }
}

/// The text as it prints: line ends kept, other unprintable bytes as ·.
fn printable(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace('\u{fffd}', "·")
}

fn averages(run: &[Drawn]) -> (f64, f64) {
    let n = run.len().max(1) as f64;
    let h = run.iter().map(|d| d.entropy).sum::<f64>() / n;
    let b = run.iter().map(|d| d.bits).sum::<f64>() / n;
    (h, b)
}

/// The model's own average entropy and bits a byte on held-out text.
fn held_out(src: &Source, text: &[u8]) -> (f64, f64, usize) {
    let tail = &text[split_point(text)..];
    let mut t = vec![b'\n'; src.known()];
    t.extend_from_slice(tail);
    let (mut h, mut b) = (0.0, 0.0);
    for i in src.known()..t.len() {
        let mut p = src.scores(&t[..i]);
        shares(&mut p);
        h += entropy(&p);
        b -= (p[t[i] as usize] as f64).log2();
    }
    let n = tail.len() as f64;
    (h / n, b / n, tail.len())
}

fn one_run(
    src: &Source,
    d: &Dial,
    start: &[u8],
    n: usize,
    seed: u64,
    show: bool,
    save: Option<&str>,
) -> Result<(), String> {
    let run = generate(src, d, start, n, seed);
    let bytes: Vec<u8> = run.iter().map(|x| x.byte).collect();
    if show {
        println!("step  byte    chance  entropy (bits)  kept");
        for (i, x) in run.iter().enumerate() {
            println!(
                "{:>4}  {:<6} {:>7.3}  {:>14.3}  {:>4}",
                i + 1,
                shown(x.byte),
                x.chance,
                x.entropy,
                x.kept
            );
        }
        println!();
    }
    println!("{}{}", printable(start), printable(&bytes));
    println!();
    let (h, b) = averages(&run);
    println!("bytes drawn:                       {n}");
    println!("average entropy of the draws:      {h:.3} bits a byte");
    println!("bits a byte by the model itself:   {b:.3}");
    println!("8-byte pieces never seen before:   {:.3}", fresh(&bytes));
    if let Some((c, at)) = loop_of(&bytes) {
        println!("goes round a {c}-byte loop from byte {}", at + 1);
    }
    let mut all = start.to_vec();
    all.extend_from_slice(&bytes);
    if d.green != 0.0 {
        let (g, m, z) = detect(&all, d.key, false);
        println!("green bytes: {g} of {m}, z = {z:.2}");
    }
    if let Some(path) = save {
        std::fs::write(path, &all).map_err(|e| format!("{path}: {e}"))?;
        println!("saved: {path}, {} bytes", all.len());
    }
    println!(
        "Mitali's slip: {h:.3} bits a byte of entropy in the draws, {b:.3} \
         by the model itself ({n} bytes, {}, seed {seed})",
        about(d)
    );
    Ok(())
}

/// The dial in words, for the slip.
fn about(d: &Dial) -> String {
    let mut s = if d.temp > 0.0 {
        format!("temperature {}", d.temp)
    } else {
        "greedy".to_string()
    };
    if d.top_k > 0 {
        s += &format!(", top-k {}", d.top_k);
    }
    if d.top_p < 1.0 {
        s += &format!(", top-p {}", d.top_p);
    }
    if d.green != 0.0 {
        s += &format!(", green nudge {}", d.green);
    }
    s
}

const TEMPS: [f32; 8] = [0.0, 0.25, 0.5, 1.0, 1.1, 1.25, 1.5, 2.0];

fn dial_table(src: &Source, text: &[u8], start: &[u8], n: usize, seed: u64) {
    println!(
        "{n} bytes drawn after {:?}, seed {seed}, at each temperature \
         (0 = greedy)",
        printable(start)
    );
    println!();
    println!(
        "temp  entropy (bits a byte)  bits a byte by the model  fresh 8-byte  loop"
    );
    for t in TEMPS {
        let d = Dial {
            temp: t,
            ..Dial::PLAIN
        };
        let run = generate(src, &d, start, n, seed);
        let bytes: Vec<u8> = run.iter().map(|x| x.byte).collect();
        let (h, b) = averages(&run);
        let lp = match loop_of(&bytes) {
            Some((c, at)) => format!("{c} bytes from byte {}", at + 1),
            None => "none".to_string(),
        };
        println!(
            "{t:>4.2}  {h:>21.3}  {b:>24.3}  {:>12.3}  {lp}",
            fresh(&bytes)
        );
    }
    let (h, b, len) = held_out(src, text);
    println!(
        "held-out text ({len} bytes): entropy {h:.3}, bits a byte by the \
         model {b:.3}"
    );
    for t in [0.0, 0.5, 1.0, 1.5] {
        let d = Dial {
            temp: t,
            ..Dial::PLAIN
        };
        let run = generate(src, &d, start, 160, seed);
        let bytes: Vec<u8> = run.iter().map(|x| x.byte).collect();
        println!();
        println!("temp {t}:");
        println!("{}{}", printable(start), printable(&bytes));
    }
}

const CUTS: [(&str, usize, f32); 7] = [
    ("none", 0, 1.0),
    ("top-k 40", 40, 1.0),
    ("top-k 10", 10, 1.0),
    ("top-k 2", 2, 1.0),
    ("top-p 0.95", 0, 0.95),
    ("top-p 0.9", 0, 0.9),
    ("top-p 0.5", 0, 0.5),
];

fn cuts_table(src: &Source, text: &[u8], start: &[u8], n: usize, seed: u64) {
    let tail = &text[split_point(text)..];
    let mut t = vec![b'\n'; src.known()];
    t.extend_from_slice(tail);
    // each cut: kept, chance cut, entropy after, held-out bytes cut away
    let mut sums = [(0.0f64, 0.0f64, 0.0f64, 0usize); 7];
    let mut before = 0.0;
    for i in src.known()..t.len() {
        let mut p = src.scores(&t[..i]);
        shares(&mut p);
        before += entropy(&p);
        for (s, &(_, k, top)) in sums.iter_mut().zip(&CUTS) {
            let mut q = p.clone();
            let (kept, held) = cut(&mut q, k, top);
            s.0 += kept as f64;
            s.1 += 1.0 - held as f64;
            s.2 += entropy(&q);
            s.3 += (q[t[i] as usize] == 0.0) as usize;
        }
    }
    let m = tail.len() as f64;
    println!(
        "every step of the held-out text ({} bytes), temperature 1: the \
         entropy before any cut is {:.3} bits a byte",
        tail.len(),
        before / m
    );
    println!();
    println!(
        "cut          kept (avg)  chance cut  entropy after  bits removed  \
         held-out bytes cut away"
    );
    for (s, (name, _, _)) in sums.iter().zip(&CUTS) {
        println!(
            "{name:<11}  {:>10.1}  {:>10.3}  {:>13.3}  {:>12.3}  {:>8} ({:.1}%)",
            s.0 / m,
            s.1 / m,
            s.2 / m,
            (before - s.2) / m,
            s.3,
            100.0 * s.3 as f64 / m
        );
    }
    println!();
    println!(
        "{n} bytes drawn after {:?}, seed {seed}, with each cut",
        printable(start)
    );
    println!();
    println!(
        "cut          entropy (bits a byte)  bits a byte by the model  fresh 8-byte"
    );
    let mut texts = Vec::new();
    for (name, k, top) in CUTS {
        let d = Dial {
            top_k: k,
            top_p: top,
            ..Dial::PLAIN
        };
        let run = generate(src, &d, start, n, seed);
        let bytes: Vec<u8> = run.iter().map(|x| x.byte).collect();
        let (h, b) = averages(&run);
        println!("{name:<11}  {h:>21.3}  {b:>24.3}  {:>12.3}", fresh(&bytes));
        texts.push((name, bytes));
    }
    for (name, bytes) in texts {
        println!();
        println!("{name}:");
        println!(
            "{}{}",
            printable(start),
            printable(&bytes[..bytes.len().min(160)])
        );
    }
}

fn needs_table(
    src: &Source,
    delta: f32,
    key: u64,
    text: &[u8],
    runs: usize,
    seed: u64,
) {
    let lens = [25, 50, 100, 200, 400, 800];
    let longest = *lens.last().unwrap();
    println!(
        "{runs} samples of {longest} bytes, nudge {delta} on the green half, \
         key {key}, seeds {seed} on; z over the first N bytes; z > 4 counts \
         as found"
    );
    let d = Dial {
        green: delta,
        key,
        ..Dial::PLAIN
    };
    let plain = Dial::PLAIN;
    let mut marked = Vec::new();
    let (mut cost, mut cost0, mut h, mut h0) = (0.0, 0.0, 0.0, 0.0);
    for r in 0..runs {
        let w = generate(src, &d, b"", longest + 1, seed + r as u64);
        let p = generate(src, &plain, b"", longest + 1, seed + r as u64);
        cost += averages(&w).1 / runs as f64;
        cost0 += averages(&p).1 / runs as f64;
        h += averages(&w).0 / runs as f64;
        h0 += averages(&p).0 / runs as f64;
        marked.push(w.iter().map(|x| x.byte).collect::<Vec<u8>>());
    }
    let tail = &text[split_point(text)..];
    for once in [false, true] {
        println!();
        println!(
            "{}",
            if once {
                "each pair of bytes counted once (repeats skipped)"
            } else {
                "every byte counted"
            }
        );
        println!(
            "bytes N  marked: z (avg)  found     held-out: z (avg)  \
             found  of windows"
        );
        for n in lens {
            let zs: Vec<f64> = (marked.iter())
                .map(|t| detect(&t[..=n], key, once).2)
                .collect();
            let found = zs.iter().filter(|&&z| z > 4.0).count();
            let avg = zs.iter().sum::<f64>() / zs.len() as f64;
            let hz: Vec<f64> = (tail.chunks_exact(n + 1))
                .map(|c| detect(c, key, once).2)
                .collect();
            let hf = hz.iter().filter(|&&z| z > 4.0).count();
            let havg = hz.iter().sum::<f64>() / hz.len().max(1) as f64;
            println!(
                "{n:>7}  {avg:>14.2}  {found:>3}/{runs}  {havg:>17.2}  {hf:>5}  \
                 {:>10}",
                hz.len()
            );
        }
    }
    println!();
    println!(
        "same seeds, marked and unmarked: entropy {h:.3} and {h0:.3} bits a \
         byte; bits a byte by the model {cost:.3} and {cost0:.3}"
    );
}

/// Text written without any key, tested with many keys: the held-out
/// text's share of green bytes, its z, and how many of its 400-byte
/// windows pass z > 4, counting every byte or each pair once.
fn keys_table(text: &[u8], keys: u64, window: usize) {
    let tail = &text[split_point(text)..];
    println!(
        "the held-out text ({} bytes), written with no key, tested with \
         keys 1 to {keys} and taar's key {KEY}",
        tail.len()
    );
    println!();
    println!(
        "key         every byte: green share  z (whole text)  {window}-byte \
         windows with z > 4   each pair once: windows with z > 4"
    );
    for key in (1..=keys).chain([KEY]) {
        let (g, n, z) = detect(tail, key, false);
        let w: Vec<&[u8]> = tail.chunks_exact(window + 1).collect();
        let flagged =
            |once| w.iter().filter(|c| detect(c, key, once).2 > 4.0).count();
        println!(
            "{key:<10}  {:>22.3}  {z:>14.1}  {:>12} of {}  {:>26} of {}",
            g as f64 / n as f64,
            flagged(false),
            w.len(),
            flagged(true),
            w.len()
        );
    }
}

fn chai() {
    println!("the chai stall: five drinks, five scores");
    println!();
    println!("temp   chai  coffee  lassi  nimbu-pani  kadha   entropy (bits)");
    for t in [0.5f32, 1.0, 2.0] {
        let s: Vec<f32> = CHAI.iter().map(|c| c.1).collect();
        let mut p = dialled(&s, t);
        shares(&mut p);
        print!("{t:>4.1}");
        for x in &p {
            print!("  {x:>5.3}");
        }
        println!("   {:>14.3}", entropy(&p));
    }
    println!("ceiling: log2 5 = {:.3} bits", 5f64.log2());
}

fn source_of(
    net: Option<String>,
    counts: Option<(String, String)>,
) -> Result<Source, String> {
    match (net, counts) {
        (Some(path), None) => {
            let bytes =
                std::fs::read(&path).map_err(|e| format!("{path}: {e}"))?;
            let (n, _, _) =
                net::load(&bytes).map_err(|e| format!("{path}: {e}"))?;
            Ok(Source::Net(n))
        }
        (None, Some((k, book))) => {
            let k: usize = k
                .parse()
                .map_err(|_| format!("--counts: not a number: {k:?}"))?;
            let text =
                std::fs::read(&book).map_err(|e| format!("{book}: {e}"))?;
            let mut m = Adaptive::new(k);
            m.read(&text[..split_point(&text)]);
            Ok(Source::Counts(m, k))
        }
        _ => Err(USAGE.to_string()),
    }
}

const USAGE: &str = "usage: taar sample (--net NET | --counts K BOOK) \
     [--temp T | --greedy] [--top-k K] [--top-p P] [--green D] [--key KEY] \
     [--seed S] [--bytes N] [--show] [--save OUT] [START], taar sample --net \
     NET (--dial TEXT | --cuts TEXT | --needs D TEXT) [START], taar sample \
     --keys TEXT, taar sample [--key KEY] --detect FILE, or taar sample \
     --chai";

pub fn main(args: &[String]) -> Result<(), String> {
    let mut a: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut flag = |f: &str, words: usize| -> Option<Vec<String>> {
        let i = a.iter().position(|x| *x == f)?;
        let got: Vec<String> = a
            .drain(i..(i + 1 + words).min(a.len()))
            .skip(1)
            .map(String::from)
            .collect();
        Some(got)
    };
    let num =
        |v: Option<Vec<String>>, f: &str, d: f64| -> Result<f64, String> {
            match v {
                None => Ok(d),
                Some(w) => w
                    .first()
                    .and_then(|s| s.parse::<f64>().ok())
                    .filter(|x| x.is_finite() && *x >= 0.0)
                    .ok_or(format!("{f}: not a number: {w:?}")),
            }
        };
    let chai_f = flag("--chai", 0).is_some();
    let greedy = flag("--greedy", 0).is_some();
    let show = flag("--show", 0).is_some();
    let cuts_f = flag("--cuts", 1).and_then(|v| v.into_iter().next());
    let temp = num(flag("--temp", 1), "--temp", 1.0)? as f32;
    let top_k = num(flag("--top-k", 1), "--top-k", 0.0)? as usize;
    let top_p = num(flag("--top-p", 1), "--top-p", 1.0)? as f32;
    let green = num(flag("--green", 1), "--green", 0.0)? as f32;
    let seed = num(flag("--seed", 1), "--seed", SEED as f64)? as u64;
    let bytes = flag("--bytes", 1);
    let given = bytes.is_some();
    let n = num(bytes, "--bytes", 400.0)? as usize;
    let runs = num(flag("--runs", 1), "--runs", 20.0)? as usize;
    let key = num(flag("--key", 1), "--key", KEY as f64)? as u64;
    let net_f = flag("--net", 1).and_then(|v| v.into_iter().next());
    let counts = flag("--counts", 2)
        .filter(|v| v.len() == 2)
        .map(|v| (v[0].clone(), v[1].clone()));
    let dial_f = flag("--dial", 1).and_then(|v| v.into_iter().next());
    let needs = flag("--needs", 2);
    let detect_f = flag("--detect", 1).and_then(|v| v.into_iter().next());
    let save = flag("--save", 1).and_then(|v| v.into_iter().next());
    let keys_f = flag("--keys", 1).and_then(|v| v.into_iter().next());
    if chai_f {
        chai();
        return Ok(());
    }
    if let Some(f) = keys_f {
        let text = std::fs::read(&f).map_err(|e| format!("{f}: {e}"))?;
        keys_table(&text, 10, 400);
        return Ok(());
    }
    if let Some(f) = detect_f {
        let text = std::fs::read(&f).map_err(|e| format!("{f}: {e}"))?;
        for once in [false, true] {
            let (g, m, z) = detect(&text, key, once);
            let how = if once { "pairs met once" } else { "bytes" };
            println!("{f}: {g} green of {m} {how}, z = {z:.2}");
        }
        return Ok(());
    }
    if top_p <= 0.0 || top_p > 1.0 || n == 0 || n > 100_000 {
        return Err(
            "--top-p must be above 0 and at most 1, --bytes 1 to 100000"
                .to_string(),
        );
    }
    let start = match a.as_slice() {
        [] => Vec::new(),
        [s] => s.as_bytes().to_vec(),
        _ => return Err(USAGE.to_string()),
    };
    let src = source_of(net_f, counts)?;
    if let Some(t) = dial_f {
        let text = std::fs::read(&t).map_err(|e| format!("{t}: {e}"))?;
        dial_table(&src, &text, &start, if given { n } else { 2000 }, seed);
        return Ok(());
    }
    if let Some(t) = cuts_f {
        let text = std::fs::read(&t).map_err(|e| format!("{t}: {e}"))?;
        cuts_table(&src, &text, &start, n, seed);
        return Ok(());
    }
    if let Some(v) = needs {
        let [d, t] = v.as_slice() else {
            return Err(USAGE.to_string());
        };
        let d = num(Some(vec![d.clone()]), "--needs", 0.0)? as f32;
        let text = std::fs::read(t).map_err(|e| format!("{t}: {e}"))?;
        needs_table(&src, d, key, &text, runs.max(1), seed);
        return Ok(());
    }
    let d = Dial {
        temp: if greedy { 0.0 } else { temp },
        top_k,
        top_p,
        green,
        key,
    };
    one_run(&src, &d, &start, n, seed, show, save.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chai_stall_is_worked_as_the_chapter_works_it() {
        let s: Vec<f32> = CHAI.iter().map(|c| c.1).collect();
        let h: Vec<i64> = [0.5f32, 1.0, 2.0]
            .iter()
            .map(|&t| {
                let mut p = dialled(&s, t);
                shares(&mut p);
                (entropy(&p) * 1000.0).round() as i64
            })
            .collect();
        assert_eq!(h, [471, 1505, 2101]);
    }

    #[test]
    fn a_cut_keeps_the_likeliest_and_shares_out_again() {
        let mut p = [0.5f32, 0.3, 0.15, 0.05];
        let (k, held) = cut(&mut p, 2, 1.0);
        assert_eq!(k, 2);
        assert!((held - 0.8).abs() < 1e-6);
        assert!((p[0] - 0.625).abs() < 1e-6 && p[2] == 0.0);
        let mut q = [0.5f32, 0.3, 0.15, 0.05];
        assert_eq!(cut(&mut q, 0, 0.9).0, 3);
    }

    #[test]
    fn every_green_list_is_half() {
        for b in [0u8, 32, 65, 255] {
            assert_eq!(green_list(KEY, b).iter().filter(|&&g| g).count(), 128);
        }
        assert_ne!(green_list(KEY, 1), green_list(KEY, 2));
    }

    #[test]
    fn z_is_worked_as_the_chapter_works_it() {
        assert_eq!(z_score(8, 16), 0.0);
        assert_eq!(z_score(16, 16), 4.0);
        assert!((z_score(60, 100) - 2.0).abs() < 1e-12);
    }

    #[test]
    fn a_draw_follows_the_chances_and_the_seed() {
        let p = [0.0f32, 0.75, 0.25, 0.0];
        let mut r = Seeded::new(SEED);
        let mut c = [0usize; 4];
        for _ in 0..4000 {
            c[draw(&p, &mut r) as usize] += 1;
        }
        assert_eq!(c[0] + c[3], 0);
        assert!((2800..3200).contains(&c[1]), "{c:?}");
        let mut a = Seeded::new(7);
        let mut b = Seeded::new(7);
        assert_eq!(draw(&p, &mut a), draw(&p, &mut b));
    }

    #[test]
    fn a_loop_is_found_where_it_starts() {
        let t = b"ABCDEFGHIJ the cat the cat the cat the cat the cat ";
        let (c, at) = loop_of(t).unwrap();
        assert_eq!(c, 8);
        assert_eq!(&t[at..at + 8], b" the cat");
    }
}
