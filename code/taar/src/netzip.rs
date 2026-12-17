//! Prediction is compression (chapter 10): chapter 9's byte guesser hands
//! its chances to chapter 5's coder. Both ends run the same network on the
//! bytes they already have, so the far end needs the coded digits and its
//! own copy of the network, and nothing else.
//!
//!   taar netzip --net NET [--counts K BOOK] --encode [--held-out]
//!               [--system] FILE OUT
//!                    FILE (or its last 10%) coded by the network's
//!                    chances; with --counts, by the network and chapter
//!                    6's counts (K bytes known, read on BOOK's first 90%,
//!                    then fixed) together; with --system, by chances made
//!                    with the system's own e^x and tanh
//!   taar netzip --net NET [--counts K BOOK] --decode IN OUT   read back
//!   taar netzip --net NET --show MESSAGE    MESSAGE byte by byte: each
//!                    byte's chance, its marks, the digits written so far
//!
//! The chances are floats (f32). They become whole-number marks before the
//! coder sees them, and both ends must get every mark the same, so both
//! make every chance with the same steps in the same order: one byte's
//! chances always come from one call of `Net::chances`, on one thread, with
//! chapter 9's e^x and tanh made of + and × only.

use std::path::Path;
use std::time::Instant;

use crate::arith::{Decoder, Encoder, Model};
use crate::data::split_point;
use crate::huffman::Digits;
use crate::model::Adaptive;
use crate::net::{self, BYTES, Net, SHARDS};

/// Marks shared out by the chances, after 1 mark for every byte: chapter
/// 6's rule, so a guess has at most 2^16 = 65,536 marks.
pub const SHARED: f64 = ((1u64 << 16) - BYTES as u64) as f64;

/// One guess as chapter 5's coder wants it: where every byte's stretch of
/// whole-number marks starts (and, last, the total).
pub struct Marks {
    starts: Vec<u64>,
}

impl Marks {
    /// 1 mark for every byte, then the 65,280 shared out by the chances,
    /// each share rounded down.
    pub fn new(chances: &[f32]) -> Marks {
        let mut starts = vec![0];
        let mut at = 0;
        for &p in chances {
            at += 1 + (p as f64 * SHARED) as u64;
            starts.push(at);
        }
        Marks { starts }
    }

    /// Two guessers' marks on one ruler: each byte's stretch is its marks
    /// from the first plus its marks from the second. Both rulers are about
    /// 65,536 marks long, so each guesser's chance counts about half.
    pub fn with(&self, counts: &[u64]) -> Marks {
        let mut starts = vec![0];
        let mut at = 0;
        for (b, &c) in counts.iter().enumerate() {
            at += self.starts[b + 1] - self.starts[b] + c;
            starts.push(at);
        }
        Marks { starts }
    }
}

impl Model for Marks {
    fn total(&self) -> u64 {
        self.starts[BYTES]
    }
    fn stretch(&self, s: usize) -> (u64, u64) {
        (self.starts[s], self.starts[s + 1])
    }
    fn find(&self, c: u64) -> usize {
        self.starts.partition_point(|&start| start <= c) - 1
    }
}

/// Where the chances come from: the network with taar's own e^x and tanh
/// (chapter 9's, + and × only), or the same network with the system's
/// (Rust's `exp` and `tanh`, which ask the machine's maths library).
#[derive(Clone, Copy, PartialEq)]
pub enum Maths {
    Own,
    System,
}

/// What both ends hold: the network, and, if asked, chapter 6's counts,
/// read on a book and then fixed.
pub struct Guesser {
    pub net: Net,
    pub counts: Option<Adaptive>,
    /// FNV-1a over the counts' order and the bytes they read (0: none)
    read: u64,
}

impl Guesser {
    pub fn new(net: Net) -> Guesser {
        Guesser {
            net,
            counts: None,
            read: 0,
        }
    }

    /// Add chapter 6's counts, `k` bytes known, read on `book` and fixed.
    pub fn with_counts(mut self, k: usize, book: &[u8]) -> Guesser {
        let mut counts = Adaptive::new(k);
        counts.read(book);
        self.read = fnv(fnv(FNV_START, &(k as u32).to_le_bytes()), book);
        self.counts = Some(counts);
        self
    }

    /// The marks for the byte after `before` (which ends with at least the
    /// network's `known` bytes).
    pub fn marks(&self, before: &[u8], maths: Maths) -> (Marks, f32) {
        self.marks_of(before, maths, None)
    }

    /// The marks, and the network's own chance of `byte` (for the bits by
    /// the chances; 0 when no byte is given).
    fn marks_of(
        &self,
        before: &[u8],
        maths: Maths,
        byte: Option<u8>,
    ) -> (Marks, f32) {
        let c = chances(&self.net, before, maths);
        let p = byte.map_or(0.0, |b| c[b as usize]);
        let m = Marks::new(&c);
        match &self.counts {
            None => (m, p),
            Some(counts) => (m.with(&counts.counts(before)), p),
        }
    }
}

/// The chances of the byte after `before`, by the network alone.
pub fn chances(net: &Net, before: &[u8], maths: Maths) -> Vec<f32> {
    let seen = &before[before.len() - net.known..];
    match maths {
        Maths::Own => net.chances(seen),
        Maths::System => system_chances(net, seen),
    }
}

/// The way forward of `Net::chances` step for step, with Rust's own
/// `tanh` and `exp` in place of chapter 9's.
fn system_chances(net: &Net, seen: &[u8]) -> Vec<f32> {
    let (w, h) = (net.width, net.hidden);
    let mut x: Vec<f32> = Vec::new();
    for &b in seen {
        x.extend_from_slice(&net.p[b as usize * w..(b as usize + 1) * w]);
    }
    let mut at = BYTES * w; // the layers follow the embeddings
    for (n, n_out) in [h, h, BYTES].into_iter().enumerate() {
        let b = at + x.len() * n_out;
        let mut y = net.p[b..b + n_out].to_vec();
        net::weighted_sums(&x, &net.p[at..b], &mut y, x.len());
        if n < 2 {
            y.iter_mut().for_each(|v| *v = v.tanh());
        }
        at = b + n_out;
        x = y;
    }
    let m = x.iter().fold(f32::MIN, |a, &b| a.max(b));
    let mut total = 0.0;
    for s in x.iter_mut() {
        *s = (*s - m).exp();
        total += *s;
    }
    x.iter_mut().for_each(|s| *s /= total);
    x
}

/// The text with `known` line ends in front: what the network sees before
/// the first byte, as if the text began a new paragraph.
pub fn padded(known: usize, text: &[u8]) -> Vec<u8> {
    let mut t = vec![b'\n'; known];
    t.extend_from_slice(text);
    t
}

/// One byte, priced: its stretch, its guess's total, and its surprise by
/// the network's chance itself, before the chances became marks.
#[derive(Clone, Copy)]
pub struct Priced {
    pub a: u64,
    pub b: u64,
    pub total: u64,
    pub bits: f64,
}

/// Every byte of `text` priced. The encoder has the whole text, so every
/// guess can be made at once: the positions are cut into SHARDS parts,
/// shared among `threads` threads. Each byte's marks come from one call of
/// `marks_of`, whatever the thread, so threads change the time only.
pub fn price(
    g: &Guesser,
    text: &[u8],
    maths: Maths,
    threads: usize,
) -> Vec<Priced> {
    let t = padded(g.net.known, text);
    let part = text.len().div_ceil(SHARDS).max(1);
    let one = |i: usize| {
        let byte = text[i];
        let (m, p) = g.marks_of(&t[..i + g.net.known], maths, Some(byte));
        let (a, b) = m.stretch(byte as usize);
        Priced {
            a,
            b,
            total: m.total(),
            bits: (1.0 / p as f64).log2(),
        }
    };
    let threads = threads.clamp(1, SHARDS);
    let mut parts: Vec<(usize, Vec<Priced>)> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads)
            .map(|th| {
                let one = &one;
                sc.spawn(move || {
                    let mut mine = Vec::new();
                    for s in (th..SHARDS).step_by(threads) {
                        let end = ((s + 1) * part).min(text.len());
                        let from = (s * part).min(end);
                        mine.push((s, (from..end).map(one).collect()));
                    }
                    mine
                })
            })
            .collect();
        hs.into_iter()
            .flat_map(|h| h.join().expect("a part's thread"))
            .collect()
    });
    parts.sort_by_key(|p| p.0);
    parts.into_iter().flat_map(|p| p.1).collect()
}

/// The coder, over the priced bytes in order.
pub fn encode(priced: &[Priced]) -> Digits {
    let mut e = Encoder::default();
    for p in priced {
        e.encode((p.a, p.b), p.total);
    }
    e.finish()
}

/// Read `n` bytes back, one at a time: the guesser needs each byte before
/// it can guess the next, so the decoder cannot share the work out.
pub fn decode(g: &Guesser, digits: &Digits, n: u64) -> Vec<u8> {
    let mut t = padded(g.net.known, &[]);
    let mut d = Decoder::new(digits);
    for _ in 0..n {
        let (m, _) = g.marks(&t, Maths::Own);
        let byte = m.find(d.target(m.total()));
        d.consume(m.stretch(byte), m.total());
        t.push(byte as u8);
    }
    t.split_off(g.net.known)
}

const FNV_START: u64 = 0xcbf2_9ce4_8422_2325;

/// FNV-1a (Fowler, Noll and Vo): a short fingerprint of some bytes.
fn fnv(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// What both ends hold, as one fingerprint: the network's shape and every
/// parameter's 4 bytes, then the counts' order and the book they read.
/// Change one binary digit of one weight and it changes, so a decoder that
/// holds something else refuses the file instead of writing nonsense.
pub fn fingerprint(g: &Guesser) -> u64 {
    let n = &g.net;
    let shape = [n.known as u32, n.width as u32, n.hidden as u32];
    let mut h = FNV_START;
    for v in shape {
        h = fnv(h, &v.to_le_bytes());
    }
    for v in &n.p {
        h = fnv(h, &v.to_le_bytes());
    }
    if g.counts.is_some() {
        h = fnv(h, &g.read.to_le_bytes());
    }
    h
}

/// The file: the name `taarP`, the guesser's fingerprint (8 bytes), the
/// text's length (8 bytes), then the coded text.
const MAGIC: &[u8; 5] = b"taarP";
pub const HEAD: usize = MAGIC.len() + 8 + 8;

/// A text written with the guesser's chances: the whole file, every
/// byte's price, and the coded text's length in binary digits.
pub fn compress(
    g: &Guesser,
    text: &[u8],
    maths: Maths,
    threads: usize,
) -> (Vec<u8>, Vec<Priced>, u64) {
    let priced = price(g, text, maths, threads);
    let digits = encode(&priced);
    let mut file = MAGIC.to_vec();
    file.extend_from_slice(&fingerprint(g).to_be_bytes());
    file.extend_from_slice(&(text.len() as u64).to_be_bytes());
    file.extend_from_slice(&digits.bytes);
    (file, priced, digits.count)
}

/// Read a file `compress` wrote and give back the text.
pub fn decompress(g: &Guesser, file: &[u8]) -> Result<Vec<u8>, String> {
    let bad = || "not a file taar netzip --encode wrote".to_string();
    if file.len() < HEAD || &file[..MAGIC.len()] != MAGIC {
        return Err(bad());
    }
    let u64_at =
        |i: usize| u64::from_be_bytes(file[i..i + 8].try_into().unwrap());
    let (theirs, n) = (u64_at(5), u64_at(13));
    let ours = fingerprint(g);
    if theirs != ours {
        return Err(format!(
            "coded with another guesser (its fingerprint {theirs:016x}, \
             this one's {ours:016x})"
        ));
    }
    if n > 1 << 40 || (n > 0 && file.len() == HEAD) {
        return Err(bad());
    }
    let body = &file[HEAD..];
    let digits = Digits {
        bytes: body.to_vec(),
        count: body.len() as u64 * 8,
    };
    Ok(decode(g, &digits, n))
}

fn read(path: &str) -> Result<Vec<u8>, String> {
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

fn threads() -> usize {
    std::env::var("THREADS")
        .ok()
        .and_then(|t| t.parse().ok())
        .unwrap_or(4)
        .clamp(1, 4)
}

/// What `--net` and `--counts` name, loaded: the guesser, the network
/// file's size, and a line saying what it holds.
struct Held {
    g: Guesser,
    net_bytes: usize,
    says: String,
}

fn load(netp: &str, counts: Option<(usize, &str)>) -> Result<Held, String> {
    let f = read(netp)?;
    let (net, _, _) = net::load(&f).map_err(|e| format!("{netp}: {e}"))?;
    let mut says = format!(
        "network: {}, {} parameters, {} bytes known",
        name(netp),
        net.size(),
        net.known
    );
    let mut g = Guesser::new(net);
    if let Some((k, bookp)) = counts {
        let book = read(bookp)?;
        let first = &book[..split_point(&book)];
        says += &format!(
            "; counts: chapter 6's, up to {k} bytes known, read on the \
             first {} bytes of {}, fixed; each byte's marks from both",
            first.len(),
            name(bookp)
        );
        g = g.with_counts(k, first);
    }
    says += &format!("; fingerprint {:016x}", fingerprint(&g));
    Ok(Held {
        g,
        net_bytes: f.len(),
        says,
    })
}

fn encode_cmd(
    h: &Held,
    input: &str,
    out: &str,
    held: bool,
    maths: Maths,
) -> Result<(), String> {
    let mut text = read(input)?;
    if held {
        text = text.split_off(split_point(&text));
    }
    let th = threads();
    let t0 = Instant::now();
    let (file, priced, count) = compress(&h.g, &text, maths, th);
    let secs = t0.elapsed().as_secs_f64();
    write(out, &file)?;
    let n = text.len().max(1) as f64;
    let bits: f64 = priced.iter().map(|p| p.bits).sum();
    let marks: f64 = priced
        .iter()
        .map(|p| (p.total as f64 / (p.b - p.a) as f64).log2())
        .sum();
    if held {
        println!(
            "read: {input}, its last {} bytes (the held-out text)",
            text.len()
        );
    } else {
        println!("read: {input}, {} bytes", text.len());
    }
    println!("{}", h.says);
    if maths == Maths::System {
        println!("e^x and tanh: the system's own (Rust's exp and tanh)");
    }
    println!(
        "by the network's chances: {bits:.1} bits ({:.3} a byte); by the \
         marks: {marks:.1} bits ({:.3} a byte)",
        bits / n,
        marks / n
    );
    println!(
        "coded text: {count} binary digits, {} bytes; header {HEAD} bytes",
        file.len() - HEAD
    );
    println!("wrote: {out}, {} bytes", file.len());
    if h.g.counts.is_none() {
        println!(
            "with the network counted: {} + {} = {} bytes, {:.3} bits a byte",
            h.net_bytes,
            file.len(),
            h.net_bytes + file.len(),
            (h.net_bytes + file.len()) as f64 * 8.0 / n
        );
    }
    println!(
        "time: {secs:.2} s on {th} thread{}, {:.0} bytes a second (yours \
         will differ)",
        if th == 1 { "" } else { "s" },
        n / secs
    );
    let how = if h.g.counts.is_some() {
        "the network's and the counts' marks"
    } else {
        "the network's chances"
    };
    println!(
        "Mitali's slip: {:.3} bits a byte ({how}, arithmetic coding, header \
         included), {}{}, {} bytes",
        file.len() as f64 * 8.0 / n,
        name(input),
        if held { " held-out" } else { "" },
        text.len()
    );
    Ok(())
}

fn decode_cmd(h: &Held, input: &str, out: &str) -> Result<(), String> {
    let file = read(input)?;
    let t0 = Instant::now();
    let text = decompress(&h.g, &file)?;
    let secs = t0.elapsed().as_secs_f64();
    write(out, &text)?;
    println!("read: {input}, {} bytes", file.len());
    println!("{}", h.says);
    println!("wrote: {out}, {} bytes", text.len());
    println!(
        "time: {secs:.2} s on 1 thread, {:.0} bytes a second (yours will \
         differ)",
        text.len() as f64 / secs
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

/// `taar netzip --net NET --show MESSAGE`: the coder at work, byte by byte.
fn show(h: &Held, path: &str) -> Result<(), String> {
    let net = &h.g.net;
    let mut msg = read(path)?;
    while msg.last().is_some_and(|c| *c == b'\n' || *c == b'\r') {
        msg.pop();
    }
    let t = padded(net.known, &msg);
    let mut e = Encoder::default();
    let mut bits = 0.0;
    println!(
        "message: {}, {} bytes; before its first byte, {} line ends",
        name(path),
        msg.len(),
        net.known
    );
    println!("{}", h.says);
    println!("  #  byte    chance     marks of total   bits  digits so far");
    for (i, &b) in msg.iter().enumerate() {
        let (m, p) = h.g.marks_of(&t[..i + net.known], Maths::Own, Some(b));
        let (a, z) = m.stretch(b as usize);
        e.encode((a, z), m.total());
        let s = (m.total() as f64 / (z - a) as f64).log2();
        bits += (1.0 / p as f64).log2();
        println!(
            "{:>3}  {:<6} {p:.5}  {:>6} of {:>6}  {s:>6.3}  {:>5}",
            i + 1,
            shown(b),
            z - a,
            m.total(),
            e.digits.count
        );
    }
    let digits = e.finish();
    let back = decode(&h.g, &digits, msg.len() as u64);
    println!("read back: {}", String::from_utf8_lossy(&back));
    println!(
        "The telegram: {} bytes, {} binary digits ({bits:.3} bits by the \
         network's chances)",
        msg.len(),
        digits.count
    );
    Ok(())
}

pub fn main(args: &[String]) -> Result<(), String> {
    let mut a: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut flag = |f: &str| match a.iter().position(|x| *x == f) {
        Some(i) => {
            a.remove(i);
            true
        }
        None => false,
    };
    let maths = if flag("--system") {
        Maths::System
    } else {
        Maths::Own
    };
    let held = flag("--held-out");
    let usage = "usage: taar netzip --net NET [--counts K BOOK] --encode \
                 [--held-out] [--system] FILE OUT, taar netzip --net NET \
                 [--counts K BOOK] --decode IN OUT, or taar netzip --net NET \
                 --show MESSAGE";
    let mut counts = None;
    if let Some(i) = a.iter().position(|x| *x == "--counts") {
        let k = a.get(i + 1).and_then(|k| k.parse::<usize>().ok());
        match (k, a.get(i + 2)) {
            (Some(k), Some(&book)) if (1..=8).contains(&k) => {
                counts = Some((k, book));
                a.drain(i..i + 3);
            }
            _ => {
                return Err("--counts K BOOK: K from 1 to 8".to_string());
            }
        }
    }
    let plain = !held && maths == Maths::Own;
    match a.as_slice() {
        ["--net", n, "--encode", i, o] => {
            encode_cmd(&load(n, counts)?, i, o, held, maths)
        }
        ["--net", n, "--decode", i, o] if plain => {
            decode_cmd(&load(n, counts)?, i, o)
        }
        ["--net", n, "--show", m] if plain => show(&load(n, counts)?, m),
        _ => Err(usage.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_follow_chapter_6s_rule() {
        // a chance of 1/2 gets 1 + 32,640 marks; a chance of 0 still 1
        let mut c = vec![0.0f32; BYTES];
        c[0] = 0.5;
        c[1] = 0.5;
        let m = Marks::new(&c);
        assert_eq!(m.stretch(0), (0, 32_641));
        assert_eq!(m.stretch(2), (65_282, 65_283));
        assert_eq!(m.total(), 65_536);
        assert_eq!(m.find(32_640), 0);
        assert_eq!(m.find(32_641), 1);
        // and with a second ruler: each byte's marks from both
        let both = m.with(&[1; BYTES]);
        assert_eq!(both.stretch(0), (0, 32_642));
        assert_eq!(both.total(), 65_536 + 256);
    }

    #[test]
    fn same_file_on_any_threads_and_back() {
        let g = Guesser::new(Net::new(4, 4, 8, 7));
        let text = b"MANY HAPPY RETURNS OF THE DAY STOP 15 TODAY STOP";
        let one = compress(&g, text, Maths::Own, 1).0;
        for th in 2..=4 {
            assert_eq!(compress(&g, text, Maths::Own, th).0, one);
        }
        assert_eq!(decompress(&g, &one).unwrap(), text.to_vec());
        let empty = compress(&g, b"", Maths::Own, 4).0;
        assert_eq!(decompress(&g, &empty).unwrap(), b"");
    }

    #[test]
    fn with_counts_and_back() {
        let book = b"MANY HAPPY RETURNS STOP MANY THANKS STOP ";
        let g = Guesser::new(Net::new(4, 4, 8, 7)).with_counts(3, book);
        let text = b"MANY HAPPY RETURNS OF THE DAY STOP";
        let file = compress(&g, text, Maths::Own, 4).0;
        assert_eq!(decompress(&g, &file).unwrap(), text.to_vec());
        // the counts make the repeated words cheaper
        let alone =
            compress(&Guesser::new(Net::new(4, 4, 8, 7)), text, Maths::Own, 4)
                .0;
        assert!(file.len() < alone.len());
        // a far end whose counts read another book refuses the file
        let other = Guesser::new(Net::new(4, 4, 8, 7)).with_counts(3, b"STOP");
        assert!(decompress(&other, &file).is_err());
    }

    #[test]
    fn another_network_is_refused() {
        let g = Guesser::new(Net::new(4, 4, 8, 7));
        let file = compress(&g, b"STOP", Maths::Own, 1).0;
        let mut other = Net::new(4, 4, 8, 7);
        other.p[0] = f32::from_bits(other.p[0].to_bits() ^ 1);
        assert!(decompress(&Guesser::new(other), &file).is_err());
    }

    #[test]
    fn system_chances_follow_the_same_steps() {
        // the same network, the same layers: the chances agree to within
        // rounding, though not always to the last binary digit
        let net = Net::new(4, 4, 8, 7);
        let t = b"\n\n\nTHE DAY";
        let own = chances(&net, t, Maths::Own);
        let sys = chances(&net, t, Maths::System);
        for (x, y) in own.iter().zip(&sys) {
            assert!((x - y).abs() < 1e-5);
        }
    }
}
