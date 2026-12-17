//! Bits per weight (chapter 14): chapter 9's network stored in fewer bits.
//! The parameters are cut into blocks of 32; each block keeps one scale,
//! stored in 16 bits (fp16), and each weight keeps only a small whole
//! number, its code, on an even grid: the weight comes back as code ×
//! scale. Chapter 13's KL says how far the chances moved; chapter 10's
//! coder says what the network and a text cost together; chapter 5's coder
//! packs the codes by how common each one is.
//!
//!   taar quant NET TEXT        every setting (8, 4, 2 and 1.58 bits): bits
//!                              a weight, the file, TEXT's held-out bits a
//!                              byte, the rise, and KL a byte
//!   taar quant --mdl NET TEXT  every setting: the network's file plus all
//!                              of TEXT coded with it (chapter 10's sum)
//!   taar quant --codes NET     every setting: the codes' entropy, and the
//!                              codes coded by chapter 5's coder
//!   taar quant --bits B [--biggest] [--show K] [--codes] [--save OUT]
//!              NET [TEXT]      one setting (B = 2 to 8, or 1.58): block K
//!                              shown, the codes counted, or the network
//!                              written to OUT.tq, OUT.tqc and OUT.net
//!
//! Every step is whole-number arithmetic or one f32 division, rounding or
//! multiplication, so a network quantizes to the same codes on every
//! machine.

use crate::arith;
use crate::kl::{compare, held_out, name, read, sums, threads};
use crate::net::{self, Net, Recipe};
use crate::netzip::{self, Guesser, Maths};

/// Weights that share one scale.
pub const BLOCK: usize = 32;

/// The grid a block's weights are rounded to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Grid {
    /// B bits: the 2^B codes from -2^(B-1) to 2^(B-1) - 1. The block's
    /// biggest weight, by size, lands on the long end, -2^(B-1).
    Bits(u32),
    /// Three codes, -1, 0 and +1 (the two-pan balance). The scale is the
    /// block's average size of weight (BitNet b1.58's rule), or, with
    /// `biggest`, its biggest weight by size.
    Ternary { biggest: bool },
}

/// The settings the chapter compares, in order.
pub const SETTINGS: [Grid; 4] = [
    Grid::Bits(8),
    Grid::Bits(4),
    Grid::Bits(2),
    Grid::Ternary { biggest: false },
];

impl Grid {
    /// The lowest and highest code.
    pub fn codes(self) -> (i32, i32) {
        match self {
            Grid::Bits(b) => (-(1 << (b - 1)), (1 << (b - 1)) - 1),
            Grid::Ternary { .. } => (-1, 1),
        }
    }

    /// The bits one code takes in the packed file: B, or 1.6 for five
    /// ternary codes in a byte (3^5 = 243 patterns fit in 256).
    pub fn code_bits(self) -> f64 {
        match self {
            Grid::Bits(b) => b as f64,
            Grid::Ternary { .. } => 1.6,
        }
    }

    pub fn label(self) -> String {
        match self {
            Grid::Bits(b) => format!("{b} bits"),
            Grid::Ternary { biggest: false } => "1.58 bits".to_string(),
            Grid::Ternary { biggest: true } => "1.58, biggest".to_string(),
        }
    }

    fn byte(self) -> u8 {
        match self {
            Grid::Bits(b) => b as u8,
            Grid::Ternary { biggest } => 100 + biggest as u8,
        }
    }

    fn from_byte(b: u8) -> Option<Grid> {
        match b {
            2..=8 => Some(Grid::Bits(b as u32)),
            100 | 101 => Some(Grid::Ternary { biggest: b == 101 }),
            _ => None,
        }
    }
}

/// f32 into fp16, rounded to the nearest (ties to the even one): 1 sign
/// digit, 5 for the power of two, 10 for the digits after the point. Too
/// big a number becomes the largest fp16, 65,504.
pub fn half(x: f32) -> u16 {
    let x = x.clamp(-65504.0, 65504.0);
    let b = x.to_bits();
    let sign = ((b >> 16) & 0x8000) as u16;
    let e = ((b >> 23) & 0xff) as i32 - 127 + 15; // fp16's power of two
    let m = (b & 0x7f_ffff) | 0x80_0000; // the digits, with the leading 1
    // fp16 keeps 10 digits after the point (fewer below 2^-14): shift
    // the rest off and round
    let shift = if e >= 1 { 13 } else { (14 - e) as u32 };
    if shift > 24 {
        return sign; // too small even for the smallest fp16: 0
    }
    let mut h = m >> shift;
    let rest = m & ((1 << shift) - 1);
    let mid = 1 << (shift - 1);
    if rest > mid || (rest == mid && h & 1 == 1) {
        h += 1;
    }
    if e >= 1 {
        // a carry out of the digits moves the power of two up by one
        h = ((e as u32) << 10) + h - 0x400;
    }
    sign | h as u16
}

/// fp16 back into f32 (every fp16 is an f32 exactly).
pub fn unhalf(h: u16) -> f32 {
    let sign = ((h & 0x8000) as u32) << 16;
    let e = ((h >> 10) & 0x1f) as u32;
    let m = (h & 0x3ff) as u32;
    if e == 0 {
        let v = m as f32 / 16_777_216.0; // m × 2^-24
        return f32::from_bits(sign | v.to_bits());
    }
    f32::from_bits(sign | ((e + 112) << 23) | (m << 13))
}

/// The block's weight with the biggest size, with its sign (the first of
/// them, on a tie).
fn biggest(w: &[f32]) -> f32 {
    w.iter()
        .fold(0.0, |m: f32, &x| if x.abs() > m.abs() { x } else { m })
}

/// One block onto the grid: its scale, stored as fp16, and a code for each
/// weight. The weight comes back as code × scale.
pub fn block(w: &[f32], grid: Grid) -> (u16, Vec<i8>) {
    let (lo, hi) = grid.codes();
    let scale = match grid {
        // the long end of the grid, lo, toward the biggest weight: a
        // minus sign in the scale turns the grid round (llama.cpp's Q4_0)
        Grid::Bits(_) => biggest(w) / lo as f32,
        Grid::Ternary { biggest: true } => biggest(w).abs(),
        // BitNet b1.58's scale: the average size of a weight (§14.5)
        Grid::Ternary { biggest: false } => {
            w.iter().map(|x| x.abs()).sum::<f32>() / w.len() as f32
        }
    };
    let h = half(scale);
    let s = unhalf(h); // what the far end will multiply by
    let codes = w.iter().map(|&x| {
        if s == 0.0 {
            return 0;
        }
        (x / s).round().clamp(lo as f32, hi as f32) as i8
    });
    (h, codes.collect())
}

/// A network on a grid: its shape, one scale a block, one code a weight.
pub struct Quantized {
    pub known: usize,
    pub width: usize,
    pub hidden: usize,
    pub grid: Grid,
    pub scales: Vec<u16>,
    pub codes: Vec<i8>,
}

/// Every parameter of `net`, block by block. Chapter 9's layers are all
/// whole numbers of blocks long, so no block holds two kinds of number.
pub fn quantize(net: &Net, grid: Grid) -> Quantized {
    let mut q = Quantized {
        known: net.known,
        width: net.width,
        hidden: net.hidden,
        grid,
        scales: Vec::new(),
        codes: Vec::new(),
    };
    for w in net.p.chunks(BLOCK) {
        let (s, c) = block(w, grid);
        q.scales.push(s);
        q.codes.extend(c);
    }
    q
}

/// The network the codes stand for: each weight code × its block's scale.
pub fn restore(q: &Quantized) -> Net {
    let mut net = Net::new(q.known, q.width, q.hidden, 0);
    for (i, p) in net.p.iter_mut().enumerate() {
        *p = q.codes[i] as f32 * unhalf(q.scales[i / BLOCK]);
    }
    net
}

/// The file: `taarQ`, the shape (4 bytes each), the grid (1 byte), how
/// the codes are stored (1 byte: 0 packed, 1 by chapter 5's coder), every
/// scale (2 bytes), then the codes.
const MAGIC: &[u8; 5] = b"taarQ";
pub const HEAD: usize = MAGIC.len() + 12 + 2;

/// The codes packed: B bits each, or five ternary codes to a byte.
pub fn pack(q: &Quantized) -> Vec<u8> {
    let (lo, _) = q.grid.codes();
    let up = q.codes.iter().map(|&c| (c as i32 - lo) as u32);
    let mut out = Vec::new();
    match q.grid {
        Grid::Ternary { .. } => {
            let up: Vec<u32> = up.collect();
            for five in up.chunks(5) {
                // five codes 0, 1 or 2 as one number in base 3, below 243
                out.push(five.iter().rev().fold(0, |n, &c| n * 3 + c) as u8);
            }
        }
        Grid::Bits(b) => {
            let (mut acc, mut have) = (0u32, 0);
            for c in up {
                acc |= c << have;
                have += b;
                while have >= 8 {
                    out.push(acc as u8);
                    acc >>= 8;
                    have -= 8;
                }
            }
            if have > 0 {
                out.push(acc as u8);
            }
        }
    }
    out
}

fn unpack(grid: Grid, bytes: &[u8], n: usize) -> Option<Vec<i8>> {
    let (lo, hi) = grid.codes();
    let mut up = Vec::with_capacity(n);
    match grid {
        Grid::Ternary { .. } => {
            for &byte in bytes {
                let mut v = byte as u32;
                for _ in 0..5 {
                    up.push(v % 3);
                    v /= 3;
                }
            }
        }
        Grid::Bits(b) => {
            let (mut acc, mut have) = (0u32, 0);
            for &byte in bytes {
                acc |= (byte as u32) << have;
                have += 8;
                while have >= b {
                    up.push(acc & ((1 << b) - 1));
                    acc >>= b;
                    have -= b;
                }
            }
        }
    }
    if up.len() < n {
        return None;
    }
    up.truncate(n);
    let codes: Vec<i32> = up.iter().map(|&c| c as i32 + lo).collect();
    if codes.iter().any(|&c| c > hi) {
        return None;
    }
    Some(codes.into_iter().map(|c| c as i8).collect())
}

/// The codes as one byte each (code less the lowest code), for chapter
/// 5's coder: it counts them and codes each by its count.
fn code_bytes(q: &Quantized) -> Vec<u8> {
    let (lo, _) = q.grid.codes();
    q.codes.iter().map(|&c| (c as i32 - lo) as u8).collect()
}

/// The whole file. With `coded`, the codes go through chapter 5's coder
/// instead of being packed.
pub fn save(q: &Quantized, coded: bool) -> Result<Vec<u8>, String> {
    let mut out = MAGIC.to_vec();
    for v in [q.known, q.width, q.hidden] {
        out.extend((v as u32).to_le_bytes());
    }
    out.push(q.grid.byte());
    out.push(coded as u8);
    for s in &q.scales {
        out.extend(s.to_le_bytes());
    }
    match coded {
        false => out.extend(pack(q)),
        true => out.extend(arith::compress(&code_bytes(q))?.0),
    }
    Ok(out)
}

/// Read a file `save` wrote.
pub fn load(file: &[u8]) -> Result<Quantized, String> {
    let bad = || "not a network saved by taar quant".to_string();
    if file.len() < HEAD || &file[..MAGIC.len()] != MAGIC {
        return Err(bad());
    }
    let u32_at = |i: usize| {
        u32::from_le_bytes(file[i..i + 4].try_into().unwrap()) as usize
    };
    let (known, width, hidden) = (u32_at(5), u32_at(9), u32_at(13));
    let grid = Grid::from_byte(file[17]).ok_or_else(bad)?;
    if known == 0 || known > 64 || width == 0 || width > 64 {
        return Err(bad());
    }
    if hidden == 0 || hidden > 4096 || file[18] > 1 {
        return Err(bad());
    }
    let n = Net::new(known, width, hidden, 0).size();
    let blocks = n.div_ceil(BLOCK);
    let rest = &file[HEAD..];
    if rest.len() < 2 * blocks {
        return Err(bad());
    }
    let (s, body) = rest.split_at(2 * blocks);
    let scales: Vec<u16> = (s.as_chunks::<2>().0.iter())
        .map(|b| u16::from_le_bytes(*b))
        .collect();
    let codes = match file[18] {
        0 => unpack(grid, body, n).ok_or_else(bad)?,
        _ => {
            let up = arith::decompress(body)?;
            let (lo, hi) = grid.codes();
            if up.len() != n || up.iter().any(|&c| c as i32 + lo > hi) {
                return Err(bad());
            }
            up.iter().map(|&c| (c as i32 + lo) as i8).collect()
        }
    };
    Ok(Quantized {
        known,
        width,
        hidden,
        grid,
        scales,
        codes,
    })
}

/// How often each code comes, lowest code first.
pub fn counts(q: &Quantized) -> Vec<u64> {
    let (lo, hi) = q.grid.codes();
    let mut n = vec![0; (hi - lo + 1) as usize];
    for &c in &q.codes {
        n[(c as i32 - lo) as usize] += 1;
    }
    n
}

/// Chapter 2's entropy of the codes: each code's surprise, weighed by its
/// share, in bits a code.
pub fn entropy(counts: &[u64]) -> f64 {
    let total: u64 = counts.iter().sum();
    let t = total as f64;
    (counts.iter().filter(|&&c| c > 0))
        .map(|&c| c as f64 / t * (t / c as f64).log2())
        .sum()
}

fn bits_a_weight(file: usize, n: usize) -> f64 {
    8.0 * file as f64 / n as f64
}

fn parse_grid(s: &str, biggest: bool) -> Result<Grid, String> {
    match s {
        "1.58" => Ok(Grid::Ternary { biggest }),
        _ => match s.parse::<u32>() {
            Ok(b @ 2..=8) if !biggest => Ok(Grid::Bits(b)),
            _ => Err(format!(
                "--bits {s}: give 2 to 8, or 1.58 (--biggest goes with 1.58)"
            )),
        },
    }
}

fn load_net(path: &str) -> Result<(Net, u64, u64), String> {
    net::load(&read(path)?).map_err(|e| format!("{path}: {e}"))
}

fn header(path: &str, net: &Net) {
    println!(
        "network: {}, {} parameters in {} blocks of {BLOCK}, each block \
         with one fp16 scale",
        name(path),
        net.size(),
        net.size().div_ceil(BLOCK)
    );
}

/// `taar quant NET TEXT`: every setting on TEXT's held-out text.
fn table(
    path: &str,
    net: &Net,
    tpath: &str,
    grids: &[Grid],
) -> Result<(), String> {
    let text = read(tpath)?;
    let at = held_out(&text, net.known);
    if at.is_empty() {
        return Err(format!("{tpath}: too short"));
    }
    header(path, net);
    println!(
        "held-out text: {}, the last {} bytes; KL is KL(as trained ‖ \
         quantized), chapter 13's, in bits a byte",
        name(tpath),
        at.len()
    );
    println!(
        "setting           bits a weight  file bytes  held-out  rise    \
         KL a byte  zeros"
    );
    let file = read(path)?.len();
    let base = net::bits(net, &text, &at, threads()) / at.len() as f64;
    println!(
        "f32 (as trained)  {:>13.3}  {file:>10}  {base:>8.3}  {:>6}  \
         {:>9}  {:>5}",
        bits_a_weight(file, net.size()),
        "-",
        "-",
        "-"
    );
    let mut slip = String::new();
    for &grid in grids {
        let q = quantize(net, grid);
        let f = save(&q, false)?.len();
        let r = restore(&q);
        let s = sums(&compare(net, &r, &text, &at, threads()));
        let zeros = q.codes.iter().filter(|&&c| c == 0).count();
        println!(
            "{:<16}  {:>13.3}  {f:>10}  {:>8.3}  {:>+6.3}  {:>9.4}  \
             {:>5.3}",
            grid.label(),
            bits_a_weight(f, net.size()),
            s.bits[1],
            s.bits[1] - base,
            s.kl[0],
            zeros as f64 / q.codes.len() as f64
        );
        if grid == Grid::Bits(4) || grids.len() == 1 {
            slip = format!(
                "Mitali's slip: {:.3} bits a weight with the scales ({}): \
                 {:.3} bits a byte held-out, {:+.3} on the network as \
                 trained; KL {:.4} bits a byte; {} held-out, {} bytes",
                bits_a_weight(f, net.size()),
                grid.label(),
                s.bits[1],
                s.bits[1] - base,
                s.kl[0],
                name(tpath),
                at.len()
            );
        }
    }
    println!("{slip}");
    Ok(())
}

/// `taar quant --mdl NET TEXT`: the network's file and all of TEXT coded
/// with it, chapter 10's way, added.
fn mdl(
    path: &str,
    net: &Net,
    tpath: &str,
    grids: &[Grid],
) -> Result<(), String> {
    let text = read(tpath)?;
    header(path, net);
    println!(
        "text: {}, {} bytes, all of it coded by chapter 10's coder",
        name(tpath),
        text.len()
    );
    println!(
        "setting           network file  coded text       sum  bits a byte"
    );
    let mut rows: Vec<(String, Net, usize)> = Vec::new();
    let mut copy = Net::new(net.known, net.width, net.hidden, 0);
    copy.p = net.p.clone();
    rows.push(("f32 (as trained)".into(), copy, read(path)?.len()));
    for &grid in grids {
        let q = quantize(net, grid);
        rows.push((grid.label(), restore(&q), save(&q, false)?.len()));
    }
    let mut best = (usize::MAX, String::new());
    for (label, r, f) in rows {
        let g = Guesser::new(r);
        let (coded, _, _) = netzip::compress(&g, &text, Maths::Own, threads());
        let sum = f + coded.len();
        println!(
            "{label:<16}  {f:>12}  {:>10}  {sum:>8}  {:>11.3}",
            coded.len(),
            8.0 * sum as f64 / text.len() as f64
        );
        if sum < best.0 {
            best = (sum, label);
        }
    }
    println!(
        "Mitali's slip: the smallest sum is {} bytes, at {} ({:.3} bits a \
         byte), {}, {} bytes",
        best.0,
        best.1,
        8.0 * best.0 as f64 / text.len() as f64,
        name(tpath),
        text.len()
    );
    Ok(())
}

/// `taar quant --codes NET`: what the codes cost packed, what their
/// entropy says they could cost, and what chapter 5's coder makes of them.
fn codes(path: &str, net: &Net, grids: &[Grid]) -> Result<(), String> {
    header(path, net);
    println!(
        "setting     codes  entropy (bits a code)  packed codes  coded \
         codes  whole file  bits a weight"
    );
    for &grid in grids {
        let q = quantize(net, grid);
        let n = counts(&q);
        let packed = pack(&q).len();
        let coded = save(&q, true)?;
        let body = coded.len() - HEAD - 2 * q.scales.len();
        check_back(&q, &coded)?;
        println!(
            "{:<10}  {:>5}  {:>21.3}  {packed:>12}  {body:>11}  {:>10}  \
             {:>13.3}",
            grid.label(),
            n.len(),
            entropy(&n),
            coded.len(),
            bits_a_weight(coded.len(), net.size())
        );
    }
    println!(
        "coded codes: chapter 5's coder with the codes' own counts (the \
         counts are in its header); every file read back to the same codes"
    );
    Ok(())
}

/// Read `file` back and compare its codes and scales with `q`'s.
fn check_back(q: &Quantized, file: &[u8]) -> Result<(), String> {
    let back = load(file)?;
    if back.codes != q.codes || back.scales != q.scales {
        return Err("a saved network read back wrong".into());
    }
    Ok(())
}

/// `--bits B --show K`: block K, weight by weight.
fn show(net: &Net, grid: Grid, k: usize) -> Result<(), String> {
    let blocks = net.size().div_ceil(BLOCK);
    if k >= blocks {
        return Err(format!("--show {k}: the blocks are 0 to {}", blocks - 1));
    }
    let w = &net.p[k * BLOCK..((k + 1) * BLOCK).min(net.size())];
    let (h, c) = block(w, grid);
    let s = unhalf(h);
    println!(
        "block {k} of {blocks}, {}: biggest weight {:+.6}; scale {:+.6} \
         (fp16 {h:#06x})",
        grid.label(),
        biggest(w),
        s
    );
    println!("   #     weight  code    back   error");
    let mut sq = 0.0;
    for (i, (&x, &c)) in w.iter().zip(&c).enumerate() {
        let back = c as f32 * s + 0.0; // + 0.0: no "-0" for a code 0
        sq += ((x - back) as f64).powi(2);
        println!(
            "{i:>4}  {x:>+9.5}  {c:>4}  {back:>+7.4}  {:>+7.4}",
            x - back
        );
    }
    println!(
        "average squared error {:.7}; {} codes of {} bits and one fp16 \
         scale: {:.3} bits a weight",
        sq / w.len() as f64,
        w.len(),
        grid.code_bits(),
        grid.code_bits() + 16.0 / w.len() as f64
    );
    Ok(())
}

/// `--bits B --codes`: each code's count, share and surprise.
fn code_table(q: &Quantized) {
    let (lo, _) = q.grid.codes();
    let n = counts(q);
    let total: u64 = n.iter().sum();
    println!("{}: {} codes", q.grid.label(), total);
    println!("code     count   share  surprise (bits)");
    for (i, &c) in n.iter().enumerate() {
        let share = c as f64 / total as f64;
        let bits = if c > 0 { (1.0 / share).log2() } else { 0.0 };
        println!("{:>+4}  {c:>8}  {share:>6.3}  {bits:>15.3}", i as i32 + lo);
    }
    println!(
        "entropy: {:.3} bits a code, against {} packed",
        entropy(&n),
        q.grid.code_bits()
    );
}

/// `--bits B --save OUT`: OUT.tq (packed), OUT.tqc (codes coded) and
/// OUT.net (the restored network, chapter 9's format, for every earlier
/// command), each read back and checked.
fn save_all(
    q: &Quantized,
    out: &str,
    seed: u64,
    steps: u64,
) -> Result<(), String> {
    let write = |p: String, b: &[u8]| {
        std::fs::write(&p, b).map_err(|e| format!("{p}: {e}"))?;
        println!("wrote: {}, {} bytes", name(&p), b.len());
        Ok::<(), String>(())
    };
    for coded in [false, true] {
        let file = save(q, coded)?;
        check_back(q, &file)?;
        write(format!("{out}.{}", ["tq", "tqc"][coded as usize]), &file)?;
    }
    let recipe = Recipe {
        steps: steps as usize,
        batch: 0,
        rate: 0.0,
        seed,
    };
    write(format!("{out}.net"), &net::save(&restore(q), &recipe))?;
    println!("read back: both files give the same codes and scales");
    Ok(())
}

pub fn main(args: &[String]) -> Result<(), String> {
    let mut args: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut flag = |f: &str| match args.iter().position(|a| *a == f) {
        Some(i) => {
            args.remove(i);
            true
        }
        None => false,
    };
    let (want_mdl, want_codes, big) =
        (flag("--mdl"), flag("--codes"), flag("--biggest"));
    let mut value = |f: &str| match args.iter().position(|a| *a == f) {
        Some(i) if i + 1 < args.len() => {
            let v = args[i + 1];
            args.drain(i..i + 2);
            Ok(Some(v))
        }
        Some(_) => Err(format!("{f} needs a value")),
        None => Ok(None),
    };
    let (bits, shown, out) =
        (value("--bits")?, value("--show")?, value("--save")?);
    let usage = "usage: taar quant [--bits B [--biggest]] [--mdl] NET TEXT; \
                 taar quant [--bits B] --codes NET; taar quant --bits B \
                 (--show K | --save OUT) NET";
    let (path, tpath) = match args[..] {
        [p] => (p, None),
        [p, t] => (p, Some(t)),
        _ => return Err(usage.into()),
    };
    let grid = match bits {
        Some(b) => Some(parse_grid(b, big)?),
        None if big => return Err("--biggest goes with --bits 1.58".into()),
        None => None,
    };
    let (net, seed, steps) = load_net(path)?;
    let grids: Vec<Grid> = match grid {
        Some(g) => vec![g],
        None => SETTINGS.to_vec(),
    };
    match (grid, shown, out, want_codes, want_mdl, tpath) {
        (Some(g), Some(k), None, false, false, None) => {
            let k = k.parse().map_err(|_| format!("--show {k}: a block"))?;
            show(&net, g, k)
        }
        (Some(g), None, Some(o), false, false, None) => {
            save_all(&quantize(&net, g), o, seed, steps)
        }
        (_, None, None, true, false, None) => {
            if let Some(g) = grid {
                code_table(&quantize(&net, g));
            }
            codes(path, &net, &grids)
        }
        (_, None, None, false, true, Some(t)) => mdl(path, &net, t, &grids),
        (_, None, None, false, false, Some(t)) => table(path, &net, t, &grids),
        _ => Err(usage.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_rounds_like_fp16() {
        assert_eq!(half(1.0), 0x3c00);
        assert_eq!(half(-2.0), 0xc000);
        assert_eq!(half(65504.0), 0x7bff);
        assert_eq!(half(0.0), 0);
        assert_eq!(unhalf(half(0.05)), 0.049987793);
        assert_eq!(unhalf(0x0001), 5.9604645e-8); // the smallest fp16
        for h in (0..0x7c00u16).step_by(7) {
            assert_eq!(half(unhalf(h)), h);
            assert_eq!(half(-unhalf(h)), h | 0x8000);
        }
    }

    #[test]
    fn the_four_weights_by_hand() {
        // section 14.2: 0.12, -0.40, 0.05, 0.31 on the 4-bit grid
        let (h, c) = block(&[0.12, -0.40, 0.05, 0.31], Grid::Bits(4));
        assert_eq!(c, [2, -8, 1, 6]);
        assert_eq!(unhalf(h), unhalf(half(0.05)));
        // the biggest weight positive: the grid turns round
        let (h, c) = block(&[0.40, -0.12], Grid::Bits(4));
        assert!(unhalf(h) < 0.0);
        assert_eq!(c, [-8, 2]);
    }

    #[test]
    fn ternary_by_the_average_size() {
        let w = [0.30, -0.02, 0.10, -0.20];
        let (h, c) = block(&w, Grid::Ternary { biggest: false });
        assert_eq!(unhalf(h), unhalf(half(0.155)));
        assert_eq!(c, [1, 0, 1, -1]);
        let (_, c) = block(&w, Grid::Ternary { biggest: true });
        assert_eq!(c, [1, 0, 0, -1]);
    }

    #[test]
    fn files_read_back() {
        let net = Net::new(2, 4, 32, 7);
        for grid in SETTINGS.into_iter().chain([Grid::Bits(3)]) {
            let q = quantize(&net, grid);
            for coded in [false, true] {
                let back = load(&save(&q, coded).unwrap()).unwrap();
                assert_eq!(back.codes, q.codes);
                assert_eq!(back.scales, q.scales);
            }
        }
        assert!(load(b"taarQ").is_err());
        assert!(load(&[0; 40]).is_err());
    }

    #[test]
    fn five_ternary_codes_in_a_byte() {
        let q = Quantized {
            known: 1,
            width: 1,
            hidden: 1,
            grid: Grid::Ternary { biggest: false },
            scales: vec![],
            codes: vec![-1, 0, 1, 1, -1, 0],
        };
        // 0 + 1×3 + 2×9 + 2×27 + 0×81 = 75; then the sixth code alone
        assert_eq!(pack(&q), [75, 1]);
    }

    #[test]
    fn entropy_of_codes() {
        assert_eq!(entropy(&[1, 1, 1, 1]), 2.0);
        assert_eq!(entropy(&[5, 0]), 0.0);
    }
}
