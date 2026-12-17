//! The guessing game (chapter 3): the chance of the next letter given the
//! k letters just before it, counted in a text; the average surprise of a
//! letter when those k letters are known; and Shannon's guessing game,
//! played with the counts.
//!
//!   taar guess --after LETTERS TEXT          what came after LETTERS
//!   taar guess --order K --from TEXT FILE    FILE guessed letter by letter
//!   taar entropy --order K [--letters | --capitals] [--held-out] TEXT
//!                                            the average with K known

use std::path::Path;

use crate::entropy::entropy;
use crate::surprise::surprise;

/// The most letters a context may hold: a window of context and next
/// letter is kept as one 128-bit number, one byte a letter.
pub const MAX_ORDER: usize = 15;

/// Shannon 1951, section 2: the 27-letter alphabet, A to Z and the space.
/// Small letters become capitals, and every run of other bytes (figures,
/// punctuation, line ends) becomes one space.
pub fn letters27(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for &b in text {
        let c = b.to_ascii_uppercase();
        if c.is_ascii_uppercase() {
            out.push(c);
        } else if out.last().is_some_and(|&last| last != b' ') {
            out.push(b' ');
        }
    }
    if out.last() == Some(&b' ') {
        out.pop();
    }
    out
}

/// A window of letters as one number, one byte a letter: the letters
/// known in the high bytes, the letter that came next in the lowest.
fn key(window: &[u8]) -> u128 {
    window.iter().fold(0, |k, &b| (k << 8) | b as u128)
}

/// Every window of k + 1 letters of a text, counted: the k letters known
/// (the context) and the letter that came after them.
pub struct Counts {
    pub k: usize,
    /// (the window as one number, times seen), sorted: the windows of one
    /// context sit together, one row of the two-way table.
    windows: Vec<(u128, u64)>,
}

/// Count every window of k + 1 letters: write each window as a number,
/// sort the numbers so that equal windows sit together, count each pile.
pub fn count(text: &[u8], k: usize) -> Counts {
    let k = k.min(MAX_ORDER);
    let mut keys: Vec<u128> = text.windows(k + 1).map(key).collect();
    keys.sort_unstable();
    let mut windows: Vec<(u128, u64)> = Vec::new();
    for w in keys {
        match windows.last_mut() {
            Some((last, n)) if *last == w => *n += 1,
            _ => windows.push((w, 1)),
        }
    }
    Counts { k, windows }
}

impl Counts {
    /// The letters counted: every letter that had k letters before it.
    pub fn total(&self) -> u64 {
        self.windows.iter().map(|w| w.1).sum()
    }

    /// The rows of the table: the windows of one context, side by side.
    pub fn rows(&self) -> impl Iterator<Item = &[(u128, u64)]> {
        self.windows.chunk_by(|a, b| a.0 >> 8 == b.0 >> 8)
    }

    /// How many different contexts were seen: the rows of the table.
    pub fn contexts(&self) -> usize {
        self.rows().count()
    }

    /// One row of the two-way table: every letter seen after `context`
    /// (k letters) with its count, the most seen first (ties: the smaller
    /// byte first). Empty if the context was never seen.
    pub fn row(&self, context: &[u8]) -> Vec<(u8, u64)> {
        if context.len() != self.k {
            return Vec::new();
        }
        let c = key(context);
        let start = self.windows.partition_point(|w| w.0 >> 8 < c);
        let mut row: Vec<(u8, u64)> = self.windows[start..]
            .iter()
            .take_while(|w| w.0 >> 8 == c)
            .map(|&(w, n)| (w as u8, n))
            .collect();
        row.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        row
    }

    /// The average surprise of a letter when the k letters before it are
    /// known, in bits a letter: each row's entropy (chapter 2), weighted
    /// by the row's share of all the letters counted.
    pub fn entropy(&self) -> f64 {
        let total = self.total() as f64;
        let mut bits = 0.0;
        for row in self.rows() {
            let counts: Vec<u64> = row.iter().map(|w| w.1).collect();
            let seen: u64 = counts.iter().sum();
            bits += seen as f64 / total * entropy(&counts);
        }
        bits
    }
}

/// One letter guessed after its context: how often it came after that
/// context, how often the context came, which guess would have found it
/// (1: the first), and its surprise.
pub struct Guess {
    pub seen: u64,
    pub of: u64,
    pub guess: Option<usize>,
    pub surprise: Option<f64>,
}

/// Guess `next` after `context` the way Shannon's subject did: try the
/// letters in the order the counts give them, the most seen first.
pub fn guess(counts: &Counts, context: &[u8], next: u8) -> Guess {
    let row = counts.row(context);
    let of: u64 = row.iter().map(|r| r.1).sum();
    let at = row.iter().position(|r| r.0 == next);
    let seen = at.map_or(0, |i| row[i].1);
    Guess {
        seen,
        of,
        guess: at.map(|i| i + 1),
        surprise: surprise(seen, of),
    }
}

/// Letters of new text, scored with counts made from other text.
pub struct Score {
    pub letters: u64,
    pub never: u64,
    pub bits: f64,
}

/// Score text[from..] with `counts`: each letter's surprise given the k
/// letters before it (which may lie before `from`). A letter never seen
/// after its context has no finite surprise: it is counted in `never`,
/// and `bits` adds up the others.
pub fn score(counts: &Counts, text: &[u8], from: usize) -> Score {
    let k = counts.k;
    let mut s = Score {
        letters: 0,
        never: 0,
        bits: 0.0,
    };
    for i in from.max(k)..text.len() {
        s.letters += 1;
        match guess(counts, &text[i - k..i], text[i]).surprise {
            Some(b) => s.bits += b,
            None => s.never += 1,
        }
    }
    s
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    if path == "-" {
        let mut v = Vec::new();
        std::io::Read::read_to_end(&mut std::io::stdin(), &mut v)
            .map_err(|e| format!("standard input: {e}"))?;
        return Ok(v);
    }
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

fn name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map_or(path.to_string(), |n| n.to_string_lossy().into_owned())
}

/// Letters as a context prints them: the space as "_".
fn shown(letters: &[u8]) -> String {
    letters
        .iter()
        .map(|&b| match b {
            b' ' => '_',
            b'!'..=b'~' => b as char,
            _ => '.',
        })
        .collect()
}

/// One letter as the tables print it: the space and the line end by name.
fn letter(b: u8) -> String {
    match b {
        b' ' => "space".to_string(),
        b'\n' => "newline".to_string(),
        b'!'..=b'~' => (b as char).to_string(),
        _ => format!("byte {b}"),
    }
}

/// `taar guess --after LETTERS TEXT`: one row of the two-way table.
fn after(context: &str, path: &str) -> Result<(), String> {
    let text = read(path)?.to_ascii_uppercase();
    let ctx = context.as_bytes().to_ascii_uppercase();
    if ctx.is_empty() || ctx.len() > MAX_ORDER {
        return Err(format!("--after takes 1 to {MAX_ORDER} letters"));
    }
    let row = count(&text, ctx.len()).row(&ctx);
    let of: u64 = row.iter().map(|r| r.1).sum();
    println!("counted: {path}, {} bytes (a and A as one)", text.len());
    if of == 0 {
        println!("after {}: never seen", shown(&ctx));
        return Ok(());
    }
    println!(
        "after {}: {of} times; the letter that came next:",
        shown(&ctx)
    );
    println!("  seen  share         one in  surprise     next");
    for &(b, n) in &row {
        let s = surprise(n, of).unwrap_or(f64::NAN);
        let share = format!("{n}/{of}");
        let one_in = of as f64 / n as f64;
        println!(
            "{n:>6}  {share:<11} {one_in:>8.3}  {s:.3} bits   {}",
            letter(b)
        );
    }
    let counts: Vec<u64> = row.iter().map(|r| r.1).collect();
    println!(
        "Mitali's slip: the letter after {}, counted from {}: {} \
         different, {:.3} bits on average",
        shown(&ctx),
        name(path),
        row.len(),
        entropy(&counts)
    );
    Ok(())
}

/// `taar guess --order K --from TEXT FILE`: Shannon's game on FILE, played
/// with TEXT's counts. The first letters have fewer letters before them,
/// so they are guessed with fewer known.
fn game(k: usize, from: &str, path: &str) -> Result<(), String> {
    let text = read(from)?.to_ascii_uppercase();
    let mut msg = read(path)?.to_ascii_uppercase();
    // an editor ends a file with a newline: it is not part of the message
    while msg.last().is_some_and(|b| *b == b'\n' || *b == b'\r') {
        msg.pop();
    }
    let tables: Vec<Counts> = (0..=k).map(|j| count(&text, j)).collect();
    let letters = if k == 1 { "letter" } else { "letters" };
    println!(
        "counted: {from}, {} bytes (a and A as one), up to {k} {letters} \
         known",
        text.len()
    );
    let shown_path = if path == "-" {
        "the keyboard or a pipe"
    } else {
        path
    };
    println!("message: {shown_path}, {} bytes", msg.len());
    println!("  #  known   letter     seen       of  guess  surprise");
    let (mut bits, mut never, mut first) = (0.0, 0, 0);
    let (mut line, mut marks) = (String::new(), String::new());
    for (i, &b) in msg.iter().enumerate() {
        let j = i.min(k);
        let ctx = &msg[i - j..i];
        let g = guess(&tables[j], ctx, b);
        let known = format!("\"{}\"", shown(ctx));
        let head = format!(
            "{:>3}  {known:<7} {:<6} {:>8} {:>8}",
            i + 1,
            letter(b),
            g.seen,
            g.of
        );
        match (g.guess, g.surprise) {
            (Some(r), Some(s)) => {
                bits += s;
                println!("{head}  {r:>5}  {s:.3} bits");
            }
            _ => {
                never += 1;
                println!("{head}      -  never seen");
            }
        }
        // Shannon 1951, section 3: a dash for a letter guessed first time
        if g.guess == Some(1) {
            first += 1;
            line.push('-');
        } else {
            line.push(if b == b' ' { '_' } else { b as char });
        }
        marks.push(if g.surprise.is_none() { '^' } else { ' ' });
    }
    let plain: String = msg.iter().map(|&b| b as char).collect();
    println!("text:     {plain}");
    println!("guessed:  {line}");
    if never > 0 {
        println!("never:    {}", marks.trim_end());
    }
    println!(
        "first guess right: {first} of {} (-); never seen after the letters \
         before them: {never} (^)",
        msg.len()
    );
    println!(
        "Mitali's slip: the guessing game, up to {k} {letters} known, counted \
         from {} ({} bytes)",
        name(from),
        text.len()
    );
    let label = match Path::new(path).file_stem() {
        Some(s) if s == "telegram" => "The telegram",
        _ => "The message",
    };
    let n = msg.len();
    if never > 0 {
        println!(
            "{label}: {n} bytes; {} guessed, {bits:.3} bits; {never} never \
             seen: no finite number of bits",
            n - never
        );
    } else {
        println!("{label}: {n} bytes, {bits:.3} bits by these chances");
    }
    Ok(())
}

/// `taar guess ...`
pub fn main(args: &[String]) -> Result<(), String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["--after", letters, text] => after(letters, text),
        ["--order", k, "--from", text, file] => game(order(k)?, text, file),
        _ => Err("usage: taar guess --after LETTERS TEXT, or taar guess \
                  --order K --from TEXT FILE (FILE - reads the keyboard or \
                  a pipe)"
            .to_string()),
    }
}

fn order(k: &str) -> Result<usize, String> {
    match k.parse::<usize>() {
        Ok(k) if k <= MAX_ORDER => Ok(k),
        _ => Err(format!("--order takes a number from 0 to {MAX_ORDER}")),
    }
}

/// `taar entropy --order K [--letters | --capitals] [--held-out] TEXT`:
/// the average surprise of a letter with 0, 1, ... K letters known.
pub fn orders(args: &[&str]) -> Result<(), String> {
    let usage = || {
        format!(
            "usage: taar entropy --order K [--letters | --capitals] \
             [--held-out] TEXT (K from 0 to {MAX_ORDER})"
        )
    };
    let (mut letters, mut capitals, mut held_out) = (false, false, false);
    let (mut k, mut path) = (None, None);
    let mut rest = args.iter();
    while let Some(&a) = rest.next() {
        match a {
            "--order" => k = Some(order(rest.next().ok_or_else(usage)?)?),
            "--letters" => letters = true,
            "--capitals" => capitals = true,
            "--held-out" => held_out = true,
            p if !p.starts_with("--") && path.is_none() => path = Some(p),
            _ => return Err(usage()),
        }
    }
    let k = k.ok_or_else(usage)?;
    let path = path.ok_or_else(usage)?;
    if letters && capitals {
        return Err(usage());
    }
    let raw = read(path)?;
    let split = crate::data::split_point(&raw);
    let (text, cut, one) = if letters {
        let t = letters27(&raw);
        println!(
            "counted: {path}, {} bytes as {} letters (Shannon's 27: A to Z \
             and the space)",
            raw.len(),
            t.len()
        );
        (t, letters27(&raw[..split]).len(), "letter")
    } else if capitals {
        println!("counted: {path}, {} bytes (a and A as one)", raw.len());
        (raw.to_ascii_uppercase(), split, "byte")
    } else {
        println!("counted: {path}, {} bytes", raw.len());
        (raw, split, "byte")
    };
    if text.len() <= k {
        return Err(format!("{path}: too short for {k} letters known"));
    }
    if held_out {
        return held(&text, cut, k, one, path);
    }
    let known = if k == 1 {
        one.to_string()
    } else {
        format!("{one}s")
    };
    println!("known     rows  bits a {one}");
    let mut last = 0.0;
    for j in 0..=k {
        let c = count(&text, j);
        last = c.entropy();
        println!("{j:>5} {:>8}  {last:.3}", c.contexts());
    }
    let unit = if letters {
        "Shannon's 27 letters"
    } else {
        "bytes"
    };
    println!(
        "Mitali's slip: {last:.3} bits a {one} with {k} {known} known \
         (order-{k} entropy), {} in {unit}, {} {one}s",
        name(path),
        text.len()
    );
    Ok(())
}

/// Count on the first 90% (the training text), score the last 10% (the
/// held-out text, code/data/README.md).
fn held(
    text: &[u8],
    cut: usize,
    k: usize,
    one: &str,
    path: &str,
) -> Result<(), String> {
    println!("training text: the first 90%, {cut} {one}s");
    println!("held-out text: the last 10%, {} {one}s", text.len() - cut);
    println!("known  training text  held-out: never seen  the others");
    let mut last = (0.0, 0, 0);
    for j in 0..=k {
        let c = count(&text[..cut], j);
        let s = score(&c, text, cut);
        let rest = s.letters - s.never;
        let others = if rest > 0 {
            format!("{:.3} bits", s.bits / rest as f64)
        } else {
            "none".to_string()
        };
        let never = format!("{} of {}", s.never, s.letters);
        let bits = c.entropy();
        let train = format!("{bits:.3} bits");
        println!("{j:>5}  {train:>13}  {never:>20}  {others:>10}");
        last = (bits, s.never, s.letters);
    }
    let known = if k == 1 {
        one.to_string()
    } else {
        format!("{one}s")
    };
    println!(
        "Mitali's slip: {k} {known} known: {:.3} bits a {one} on the \
         training text of {}; on the held-out text, {} of {} {one}s never \
         seen",
        last.0,
        name(path),
        last.1,
        last.2
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.0005
    }

    #[test]
    fn shannons_alphabet() {
        assert_eq!(letters27(b" Q.  u, 15 It's"), b"Q U IT S");
        assert_eq!(letters27(b"..."), b"");
        let t = b"MANY HAPPY RETURNS OF THE DAY STOP 15 TODAY STOP";
        assert_eq!(
            letters27(t),
            b"MANY HAPPY RETURNS OF THE DAY STOP TODAY STOP"
        );
    }

    #[test]
    fn rows_of_the_two_way_table() {
        // the pairs TH, HT, TE, EQ, QU, US, ST, TS, SO, OT and again
        let c = count(b"THTEQUSTSOTHTEQUSTSO", 1);
        assert_eq!(c.row(b"T"), vec![(b'E', 2), (b'H', 2), (b'S', 2)]);
        assert_eq!(c.row(b"Q"), vec![(b'U', 2)]);
        assert_eq!(c.row(b"X"), vec![]);
        assert_eq!(c.total(), 19);
    }

    #[test]
    fn knowing_the_letter_before() {
        // ABAB...: A and B equally common, 1 bit; but after A always B
        let abab = b"ABABABABABABABABABAB";
        assert!(close(count(abab, 0).entropy(), 1.0));
        assert!(close(count(abab, 1).entropy(), 0.0));
        // AABB...: after A, A or B (1 bit); after AA always B (0 bits)
        let aabb = b"AABBAABBAABBAABBAABBA";
        assert!(close(count(aabb, 1).entropy(), 1.0));
        assert!(close(count(aabb, 2).entropy(), 0.0));
    }

    #[test]
    fn the_guess_and_the_letter_never_seen() {
        let c = count(b"STARTSTARTSTARE", 4);
        let t = guess(&c, b"STAR", b'T');
        assert_eq!((t.seen, t.of, t.guess), (2, 3, Some(1)));
        let e = guess(&c, b"STAR", b'E');
        assert_eq!(e.guess, Some(2));
        assert!(close(e.surprise.unwrap(), 3f64.log2()));
        let v = guess(&c, b"STAR", b'V'); // starve: never seen
        assert_eq!((v.guess, v.surprise), (None, None));
    }

    #[test]
    fn scoring_new_text() {
        let c = count(b"ABABABAB", 1);
        let s = score(&c, b"ABABAC", 1); // after A, C was never seen
        assert_eq!((s.letters, s.never), (5, 1));
        assert!(close(s.bits, 0.0)); // B after A and A after B: certain
    }
}
