//! What one thing tells about another (chapter 15): a two-way table of
//! pairs, the entropy of each column on its own and of the pairs as one
//! thing, and their overlap, the mutual information, in bits.
//!
//!   taar mi PAIRS.tsv
//!       one pair a line, the two things separated by a tab; a first line
//!       that starts with # names the two columns
//!   taar mi --bytes [--shuffle] [--capitals] TEXT
//!       each byte of TEXT and the byte after it
//!   taar mi --bytes --capitals TEXT --show MESSAGE
//!       the same counts, then MESSAGE's pairs one by one: what the byte
//!       before told about the byte after
//!   taar mi --figures ENGLISH HINDI
//!       two texts that say the same thing line by line: the figures (0 to
//!       9) of each line, and what one line's figures tell about the other's

use std::collections::BTreeMap;

use crate::entropy::entropy;
use crate::kl::{name, read, shown};
use crate::net::{SEED, Seeded};

/// How many times each pair (x, y) came: chapter 3's register, with any two
/// things in place of a letter and the letter after it.
pub type Pairs = BTreeMap<(u32, u32), u64>;

/// The three entropies of a two-way table, in bits.
pub struct Info {
    /// H(X): the first column on its own
    pub x: f64,
    /// H(Y): the second column on its own
    pub y: f64,
    /// H(X,Y): the pairs, each pair one thing
    pub both: f64,
}

/// Chapter 2's meter three times: on the rows' totals, on the columns'
/// totals, and on the cells of the table.
pub fn info(pairs: &Pairs) -> Info {
    let mut xs: BTreeMap<u32, u64> = BTreeMap::new();
    let mut ys: BTreeMap<u32, u64> = BTreeMap::new();
    for (&(x, y), &n) in pairs {
        *xs.entry(x).or_default() += n;
        *ys.entry(y).or_default() += n;
    }
    let h = |counts: Vec<u64>| entropy(&counts);
    Info {
        x: h(xs.into_values().collect()),
        y: h(ys.into_values().collect()),
        both: h(pairs.values().copied().collect()),
    }
}

impl Info {
    /// I(X;Y) = H(X) + H(Y) - H(X,Y): what the two columns share. Paid
    /// once as a pair, and twice when each column is paid on its own.
    pub fn mutual(&self) -> f64 {
        self.x + self.y - self.both
    }
    /// H(Y|X) = H(X,Y) - H(X): what is left of the second once the first
    /// is known, chapter 3's average with the row known.
    pub fn y_given_x(&self) -> f64 {
        self.both - self.x
    }
}

/// The pairs of a text: each byte and the byte after it.
pub fn byte_pairs(text: &[u8]) -> Pairs {
    let mut grid = vec![0u64; 256 * 256];
    for w in text.windows(2) {
        grid[w[0] as usize * 256 + w[1] as usize] += 1;
    }
    let mut pairs = Pairs::new();
    for (i, &n) in grid.iter().enumerate() {
        if n > 0 {
            pairs.insert(((i / 256) as u32, (i % 256) as u32), n);
        }
    }
    pairs
}

/// The bytes of `text` in a new order drawn from the seed (Fisher and
/// Yates): every byte kept, every neighbour lost.
pub fn shuffled(text: &[u8], seed: u64) -> Vec<u8> {
    let mut t = text.to_vec();
    let mut r = Seeded::new(seed);
    for i in (1..t.len()).rev() {
        t.swap(i, r.below(i + 1));
    }
    t
}

/// The figures of a line: every run of the digits 0 to 9, as numbers,
/// smallest first ("29 degrees ... 16 ... 8 a.m." gives 8 16 29).
pub fn figures(line: &str) -> Vec<u64> {
    let mut out: Vec<u64> = line
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse().ok())
        .collect();
    out.sort_unstable();
    out
}

/// Names for the things in a column, numbered in the order they first came.
#[derive(Default)]
struct Names(Vec<String>);

impl Names {
    fn id(&mut self, s: &str) -> u32 {
        match self.0.iter().position(|n| n == s) {
            Some(i) => i as u32,
            None => {
                self.0.push(s.to_string());
                (self.0.len() - 1) as u32
            }
        }
    }
}

fn print_info(a: &str, b: &str, i: &Info, unit: &str) {
    println!("H({a}): {:.3} bits {unit}", i.x);
    println!("H({b}): {:.3} bits {unit}", i.y);
    println!("H({a}, {b}): {:.3} bits a pair", i.both);
    println!(
        "H({b} | {a}): {:.3} bits {unit} ({b}, with {a} known)",
        i.y_given_x()
    );
    println!(
        "I({a}; {b}): {:.3} bits {unit} (mutual information: H({a}) + \
         H({b}) - H({a}, {b}))",
        i.mutual()
    );
}

/// `taar mi PAIRS.tsv`: the table, then the three entropies and the overlap.
fn table(path: &str) -> Result<(), String> {
    let text = String::from_utf8(read(path)?)
        .map_err(|_| format!("{path}: not UTF-8 text"))?;
    let (mut xs, mut ys) = (Names::default(), Names::default());
    let mut heads = ("first".to_string(), "second".to_string());
    let mut pairs = Pairs::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let (head, l) = match line.strip_prefix('#') {
            Some(h) => (true, h.trim()),
            None => (false, line),
        };
        let Some((x, y)) = l.split_once('\t') else {
            return Err(format!("{path}: a line without a tab: {line:?}"));
        };
        if head {
            heads = (x.trim().to_string(), y.trim().to_string());
            continue;
        }
        let key = (xs.id(x.trim()), ys.id(y.trim()));
        *pairs.entry(key).or_default() += 1;
    }
    if pairs.is_empty() {
        return Err(format!("{path}: no pairs"));
    }
    let n: u64 = pairs.values().sum();
    let (a, b) = (heads.0.as_str(), heads.1.as_str());
    println!("pairs: {path}, {n} pairs of {a} and {b}");
    if ys.0.len() <= 8 && xs.0.len() <= 20 {
        let w = ys.0.iter().map(|s| s.len().max(5)).collect::<Vec<_>>();
        let mut line = format!("  {:<12}", "");
        for (y, w) in ys.0.iter().zip(&w) {
            line += &format!(" {y:>w$}");
        }
        println!("{line}  {:>5}", "all");
        for (xi, x) in xs.0.iter().enumerate() {
            let mut line = format!("  {x:<12}");
            let mut row = 0;
            for (yi, w) in w.iter().enumerate() {
                let c = pairs.get(&(xi as u32, yi as u32)).copied();
                row += c.unwrap_or(0);
                line += &format!(" {:>w$}", c.unwrap_or(0));
            }
            println!("{line}  {row:>5}");
        }
        let mut line = format!("  {:<12}", "all");
        for (yi, w) in w.iter().enumerate() {
            let col: u64 = (pairs.iter())
                .filter(|(k, _)| k.1 == yi as u32)
                .map(|(_, c)| c)
                .sum();
            line += &format!(" {col:>w$}");
        }
        println!("{line}  {n:>5}");
    }
    let i = info(&pairs);
    print_info(a, b, &i, "a pair");
    println!(
        "Mitali's slip: {:.3} bits a pair (I({a}; {b}), mutual \
         information), {}, {n} pairs; H({b}) {:.3}, with {a} known {:.3}",
        i.mutual(),
        name(path),
        i.y,
        i.y_given_x()
    );
    Ok(())
}

/// `taar mi --bytes`: each byte and the byte after it.
fn bytes(path: &str, shuffle: bool, capitals: bool) -> Result<Vec<u8>, String> {
    let mut text = read(path)?;
    if text.len() < 2 {
        return Err(format!("{path}: too short"));
    }
    if capitals {
        text.make_ascii_uppercase(); // a and A as one, as telegrams were sent
    }
    if shuffle {
        text = shuffled(&text, SEED);
    }
    let pairs = byte_pairs(&text);
    println!(
        "text: {path}, {} bytes{}{}: {} pairs of a byte and the byte after \
         it, {} different",
        text.len(),
        if capitals { ", a and A as one" } else { "" },
        if shuffle {
            ", shuffled (seed 20130714: every byte kept, every neighbour lost)"
        } else {
            ""
        },
        text.len() - 1,
        pairs.len()
    );
    let i = info(&pairs);
    print_info("before", "after", &i, "a byte");
    println!(
        "Mitali's slip: {:.3} bits a byte (I(before; after), mutual \
         information), {}{}, {} bytes",
        i.mutual(),
        name(path),
        if shuffle { " shuffled" } else { "" },
        text.len()
    );
    Ok(text)
}

/// `--show MESSAGE`: each pair of MESSAGE, the after byte's surprise on its
/// own and with the byte before known (both counted in `text`), and the
/// difference: what the byte before told about it.
fn show(text: &[u8], path: &str, capitals: bool) -> Result<(), String> {
    let mut m = read(path)?;
    if capitals {
        m.make_ascii_uppercase();
    }
    while m.last().is_some_and(|b| b.is_ascii_whitespace()) {
        m.pop();
    }
    let pairs = byte_pairs(text);
    let mut col = [0u64; 256];
    let mut row = [0u64; 256];
    for (&(x, y), &n) in &pairs {
        row[x as usize] += n;
        col[y as usize] += n;
    }
    let total = (text.len() - 1) as f64;
    println!("message: {path}, {} bytes: {} pairs", m.len(), m.len() - 1);
    println!("  #  before  after   alone        with before known   told");
    let (mut told, mut seen, mut never) = (0.0, 0, 0);
    for (k, w) in m.windows(2).enumerate() {
        let (x, y) = (w[0] as usize, w[1] as usize);
        let c = pairs.get(&(x as u32, y as u32)).copied().unwrap_or(0);
        let alone = (total / col[y] as f64).log2();
        let line = format!(
            "{:3}  {:<6}  {:<6}  {alone:6.3} bits",
            k + 1,
            shown(w[0]),
            shown(w[1])
        );
        if c == 0 {
            never += 1;
            println!("{line}  never seen");
            continue;
        }
        let given = (row[x] as f64 / c as f64).log2();
        told += alone - given;
        seen += 1;
        println!("{line}  {given:6.3} bits       {:+.3} bits", alone - given);
    }
    println!(
        "Mitali's slip: the byte before told {told:.3} bits about the byte \
         after, over {seen} pairs of {} ({:.3} a pair); {never} never seen",
        name(path),
        told / seen.max(1) as f64
    );
    Ok(())
}

/// `taar mi --figures ENGLISH HINDI`.
fn figures_of(en: &str, hi: &str) -> Result<(), String> {
    let lines = |p: &str| -> Result<Vec<String>, String> {
        let t = String::from_utf8(read(p)?)
            .map_err(|_| format!("{p}: not UTF-8 text"))?;
        Ok(t.lines()
            .filter(|l| !l.trim().is_empty())
            .map(String::from)
            .collect())
    };
    let (a, b) = (lines(en)?, lines(hi)?);
    if a.len() != b.len() || a.is_empty() {
        return Err(format!(
            "{en} has {} lines and {hi} {}: they must pair up line by line",
            a.len(),
            b.len()
        ));
    }
    println!(
        "English: {en}; Hindi: {hi}; {} lines, line k of one says what line \
         k of the other says",
        a.len()
    );
    println!("line  figures (English)    figures (Hindi)");
    let (mut xs, mut ys) = (Names::default(), Names::default());
    let mut pairs = Pairs::new();
    let said = |f: &[u64]| match f {
        [] => "-".to_string(),
        _ => f.iter().map(u64::to_string).collect::<Vec<_>>().join(" "),
    };
    for (k, (l, m)) in a.iter().zip(&b).enumerate() {
        let (fa, fb) = (said(&figures(l)), said(&figures(m)));
        println!("{:4}  {fa:<20} {fb}", k + 1);
        *pairs.entry((xs.id(&fa), ys.id(&fb))).or_default() += 1;
    }
    let i = info(&pairs);
    print_info("English figures", "Hindi figures", &i, "a line");
    let all = (a.len() as f64).log2();
    println!(
        "Mitali's slip: {:.3} bits a line (I(English figures; Hindi \
         figures)), of log₂ {} = {all:.3} for which line it is",
        i.mutual(),
        a.len()
    );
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
    let (by, shuffle, capitals, figs) = (
        flag("--bytes"),
        flag("--shuffle"),
        flag("--capitals"),
        flag("--figures"),
    );
    let message = match args.iter().position(|a| *a == "--show") {
        Some(i) if i + 1 < args.len() => {
            let m = args[i + 1];
            args.drain(i..i + 2);
            Some(m)
        }
        Some(_) => return Err("--show needs a file".into()),
        None => None,
    };
    let usage = "usage: taar mi PAIRS.tsv | taar mi --bytes [--shuffle] \
                 [--capitals] TEXT [--show MESSAGE] | taar mi --figures \
                 ENGLISH HINDI";
    match (by, figs, &args[..]) {
        (true, false, [path]) => {
            let text = bytes(path, shuffle, capitals)?;
            match message {
                Some(m) => show(&text, m, capitals),
                None => Ok(()),
            }
        }
        (false, true, [en, hi]) if message.is_none() => figures_of(en, hi),
        (false, false, [path]) if message.is_none() && !shuffle => table(path),
        _ => Err(usage.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table_of(cells: &[(u32, u32, u64)]) -> Pairs {
        cells.iter().map(|&(x, y, n)| ((x, y), n)).collect()
    }

    #[test]
    fn the_counter_by_hand() {
        // §15.2: Delhi 4 MONEY, 4 GREETINGS; Patna 4 MONEY, 4 ARRIVED
        let i = info(&table_of(&[(0, 0, 4), (0, 1, 4), (1, 0, 4), (1, 2, 4)]));
        assert!((i.x - 1.0).abs() < 1e-12);
        assert!((i.y - 1.5).abs() < 1e-12);
        assert!((i.both - 2.0).abs() < 1e-12);
        assert!((i.mutual() - 0.5).abs() < 1e-12);
        assert!((i.y_given_x() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn extreme_cases() {
        // the same shares in every row: the town tells nothing
        let free =
            info(&table_of(&[(0, 0, 2), (0, 1, 2), (1, 0, 2), (1, 1, 2)]));
        assert!(free.mutual().abs() < 1e-12);
        // the row decides the column: it tells all of it
        let all = info(&table_of(&[(0, 0, 8), (1, 1, 8)]));
        assert!((all.mutual() - 1.0).abs() < 1e-12);
        // chapter 3's register: T H 4, T E 4, Q U 4, S T 2, S O 2
        let reg = info(&table_of(&[
            (0, 0, 4),
            (0, 1, 4),
            (1, 2, 4),
            (2, 3, 2),
            (2, 4, 2),
        ]));
        assert!((reg.y - 2.25).abs() < 1e-12);
        assert!((reg.y_given_x() - 0.75).abs() < 1e-12);
        assert!((reg.mutual() - 1.5).abs() < 1e-12);
    }

    #[test]
    fn bytes_and_shuffles() {
        // ABAB...: the byte before decides the byte after, 1 bit
        let t = b"AB".repeat(500);
        assert!((info(&byte_pairs(&t)).mutual() - 1.0).abs() < 1e-3);
        let s = shuffled(&t, SEED);
        let mut a = t.clone();
        let mut b = s.clone();
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a, b); // every byte kept
        assert!(info(&byte_pairs(&s)).mutual() < 0.01);
    }

    #[test]
    fn figures_of_a_line() {
        assert_eq!(
            figures("29 degrees, lowest 16. Fog until 8 a.m."),
            [8, 16, 29]
        );
        assert_eq!(figures("आज 15 की हुई"), [15]);
        assert!(figures("That is the news.").is_empty());
    }
}
