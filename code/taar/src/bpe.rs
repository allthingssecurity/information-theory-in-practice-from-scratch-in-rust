//! Why Hindi costs more (chapter 11): a tokenizer built by byte-pair
//! encoding (BPE). It starts from the 256 bytes, counts every pair of
//! neighbouring pieces inside the words of a training text, merges the most
//! frequent pair into one new piece, and repeats. The merges, in the order
//! they were learned, are the tokenizer: cutting a text applies them again.
//! A tokenizer learned from English cuts English into long pieces and
//! leaves Hindi in bytes; learned from both, it cuts both.
//!
//!   taar bpe --merges N --train FILE [--train FILE] [--held-out] TEXT...
//!       learns N merges from each training FILE, then cuts each TEXT and
//!       counts its tokens; with --held-out it learns from the first 90%
//!       of each FILE and cuts the last 10% of each TEXT (the held-out
//!       text); --sweep counts the tokens after fewer merges too
//!   taar bpe --merges N --train FILE [--train FILE] --show TEXT...
//!       the same tokenizer, each TEXT printed piece by piece
//!   taar bpe ... --save FILE   also writes the merges, one a line

use std::collections::HashMap;

use crate::data::split_point;
use crate::entropy::chars;
use crate::ppl::{word_count, word_pieces};

/// A tokenizer: its pieces (the 256 bytes, then one for each merge) and
/// its merges in the order they were learned.
pub struct Bpe {
    /// pieces[id] is the bytes the token `id` stands for
    pub pieces: Vec<Vec<u8>>,
    /// merges[r] is the pair of tokens merged r-th; it made token 256 + r
    pub merges: Vec<(u32, u32)>,
    rank: HashMap<(u32, u32), u32>,
}

impl Bpe {
    /// No merges yet: 256 pieces, one for each byte.
    pub fn bytes() -> Bpe {
        Bpe {
            pieces: (0..=255u8).map(|b| vec![b]).collect(),
            merges: Vec::new(),
            rank: HashMap::new(),
        }
    }

    /// The vocabulary: every piece the tokenizer can produce.
    pub fn vocabulary(&self) -> usize {
        self.pieces.len()
    }

    /// One more merge: the pair becomes a new piece, numbered after the
    /// last one.
    fn add(&mut self, (a, b): (u32, u32)) -> u32 {
        let id = self.pieces.len() as u32;
        let mut piece = self.pieces[a as usize].clone();
        piece.extend_from_slice(&self.pieces[b as usize]);
        self.pieces.push(piece);
        self.rank.insert((a, b), self.merges.len() as u32);
        self.merges.push((a, b));
        id
    }

    /// Only the first `n` merges: the tokenizer as it was after them.
    pub fn first(&self, n: usize) -> Bpe {
        let mut t = Bpe::bytes();
        for &m in self.merges.iter().take(n) {
            t.add(m);
        }
        t
    }
}

/// `word` with every `pair` (left to right) replaced by `id`.
fn merge(word: &[u32], pair: (u32, u32), id: u32) -> Vec<u32> {
    let mut out = Vec::with_capacity(word.len());
    let mut i = 0;
    while i < word.len() {
        if i + 1 < word.len() && (word[i], word[i + 1]) == pair {
            out.push(id);
            i += 2;
        } else {
            out.push(word[i]);
            i += 1;
        }
    }
    out
}

/// Each different word of the texts (chapter 8's word pieces: a word and
/// the spaces after it), as bytes, with how often it comes. A piece never
/// reaches across two words.
fn count_words(texts: &[&[u8]]) -> Vec<(Vec<u32>, u64)> {
    let mut seen: HashMap<&[u8], u64> = HashMap::new();
    for t in texts {
        for w in word_pieces(t) {
            *seen.entry(w).or_insert(0) += 1;
        }
    }
    let mut words: Vec<(Vec<u32>, u64)> = seen
        .into_iter()
        .map(|(w, n)| (w.iter().map(|&b| u32::from(b)).collect(), n))
        .collect();
    words.sort();
    words
}

/// Learns up to `merges` merges from the texts: count every pair of
/// neighbouring pieces inside each word (a word seen 50 times counts its
/// pairs 50 times), merge the most frequent pair everywhere, repeat. A tie
/// goes to the pair with the smaller numbers, so the same texts always give
/// the same merges. It stops early if no pair comes twice.
pub fn learn(texts: &[&[u8]], merges: usize) -> Bpe {
    let mut words = count_words(texts);
    let mut bpe = Bpe::bytes();
    while bpe.merges.len() < merges {
        let mut pairs: HashMap<(u32, u32), u64> = HashMap::new();
        for (w, n) in &words {
            for p in w.windows(2) {
                *pairs.entry((p[0], p[1])).or_insert(0) += n;
            }
        }
        let best = pairs
            .into_iter()
            .max_by(|x, y| x.1.cmp(&y.1).then(y.0.cmp(&x.0)));
        let Some((pair, seen)) = best else { break };
        if seen < 2 {
            break;
        }
        let id = bpe.add(pair);
        for (w, _) in &mut words {
            if w.windows(2).any(|p| (p[0], p[1]) == pair) {
                *w = merge(w, pair, id);
            }
        }
    }
    bpe
}

impl Bpe {
    /// One word cut into tokens: start from its bytes and keep applying
    /// the earliest-learned merge that fits, as learning did.
    pub fn cut_word(&self, word: &[u8]) -> Vec<u32> {
        let mut w: Vec<u32> = word.iter().map(|&b| u32::from(b)).collect();
        loop {
            let next = w
                .windows(2)
                .filter_map(|p| self.rank.get(&(p[0], p[1])))
                .min();
            let Some(&r) = next else { return w };
            w = merge(&w, self.merges[r as usize], 256 + r);
        }
    }

    /// A whole text cut into tokens, word by word (a word met again is cut
    /// once and remembered).
    pub fn cut(&self, text: &[u8]) -> Vec<u32> {
        let mut done: HashMap<&[u8], Vec<u32>> = HashMap::new();
        let mut out: Vec<u32> = Vec::new();
        for w in word_pieces(text) {
            out.extend_from_slice(
                done.entry(w).or_insert_with(|| self.cut_word(w)),
            );
        }
        out
    }

    /// The tokens turned back into bytes: each token's piece, in order.
    pub fn join(&self, tokens: &[u32]) -> Vec<u8> {
        tokens
            .iter()
            .flat_map(|&t| self.pieces[t as usize].iter().copied())
            .collect()
    }

    /// A piece as the tables print it: its text, with a space as _ and a
    /// line end as ⏎; bytes that are not whole characters as their numbers.
    pub fn show(&self, t: u32) -> String {
        let p = &self.pieces[t as usize];
        match std::str::from_utf8(p) {
            Ok(s) => s.replace(' ', "_").replace('\n', "⏎"),
            Err(_) => {
                let n: Vec<String> = p.iter().map(|b| b.to_string()).collect();
                format!("‹{}›", n.join(" "))
            }
        }
    }
}

/// log₂ of the vocabulary: the bits a token's number takes if every piece
/// is given the same room.
pub fn bits_a_token(vocabulary: usize) -> f64 {
    (vocabulary as f64).log2()
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// A file as taar reads it: a one-line message without the line end an
/// editor adds (the telegram is 63 bytes, not 64).
fn read_text(path: &str) -> Result<Vec<u8>, String> {
    let mut t = read(path)?;
    if t.iter().filter(|&&c| c == b'\n').count() <= 1 {
        while t.last().is_some_and(|c| *c == b'\n' || *c == b'\r') {
            t.pop();
        }
    }
    if t.is_empty() {
        return Err(format!("{path}: an empty text"));
    }
    Ok(t)
}

/// A text to cut: with --held-out its last 10% (the part no training
/// read), else the whole file.
fn text_of(path: &str, held_out: bool) -> Result<(Vec<u8>, String), String> {
    let t = read_text(path)?;
    if held_out {
        let s = split_point(&t);
        let label = format!("{} (its last 10%, the held-out text)", name(path));
        return Ok((t[s..].to_vec(), label));
    }
    Ok((t, name(path).to_string()))
}

/// One text's counts: bytes, characters, words and tokens, per piece.
fn report(bpe: &Bpe, label: &str, t: &[u8]) -> Result<usize, String> {
    let toks = bpe.cut(t);
    let (n, c, w) = (t.len(), chars(t)?.len(), word_count(t));
    let k = toks.len();
    println!("{label}: {n} bytes, {c} characters, {w} words");
    println!(
        "  {k} tokens: {:.3} bytes a token, {:.3} characters a token, \
         {:.3} tokens a word",
        n as f64 / k as f64,
        c as f64 / k as f64,
        k as f64 / w.max(1) as f64
    );
    let back = bpe.join(&toks);
    if back != t {
        return Err(format!("{label}: the tokens do not give the text back"));
    }
    let bits = k as f64 * bits_a_token(bpe.vocabulary());
    println!(
        "  as a code, {:.3} bits a token: {:.3} bits a byte; \
         read back: the same {n} bytes",
        bits_a_token(bpe.vocabulary()),
        bits / n as f64
    );
    Ok(k)
}

/// `--sweep`: the characters a token after fewer merges (the first merges
/// of a longer run are the shorter run: learning is the same, step by
/// step).
fn sweep(bpe: &Bpe, texts: &[(Vec<u8>, String)]) -> Result<(), String> {
    let short: Vec<&str> = texts
        .iter()
        .map(|(_, l)| l.split(' ').next().unwrap())
        .collect();
    println!("characters a token after the first merges:");
    print!("{:>7}", "merges");
    for s in &short {
        print!("  {s:>14}");
    }
    println!();
    let steps = [0, 250, 500, 1000, 2000, 4000, 8000];
    let total = bpe.merges.len();
    for &m in steps.iter().filter(|&&m| m < total).chain([&total]) {
        let b = bpe.first(m);
        print!("{m:>7}");
        for (t, _) in texts {
            let c = chars(t)?.len() as f64 / b.cut(t).len() as f64;
            print!("  {c:>14.3}");
        }
        println!();
    }
    Ok(())
}

pub fn main(args: &[String]) -> Result<(), String> {
    let usage = || {
        "usage: taar bpe --merges N --train FILE [--train FILE] \
         [--held-out] [--sweep | --show] [--save FILE] TEXT..."
            .to_string()
    };
    let (mut merges, mut train, mut texts) = (None, Vec::new(), Vec::new());
    let (mut sweep_, mut show, mut held, mut save) =
        (false, false, false, None);
    let mut it = args.iter().map(String::as_str);
    while let Some(a) = it.next() {
        match a {
            "--merges" => {
                let n = it.next().ok_or_else(usage)?;
                merges = Some(n.parse::<usize>().map_err(|_| {
                    format!("--merges {n}: not a whole number")
                })?);
            }
            "--train" => train.push(it.next().ok_or_else(usage)?),
            "--save" => save = Some(it.next().ok_or_else(usage)?),
            "--sweep" => sweep_ = true,
            "--show" => show = true,
            "--held-out" => held = true,
            s if s.starts_with("--") => return Err(usage()),
            s => texts.push(s),
        }
    }
    let Some(merges) = merges else {
        return Err(usage());
    };
    if train.is_empty() || texts.is_empty() || (sweep_ && show) {
        return Err(usage());
    }
    let files: Vec<Vec<u8>> = train
        .iter()
        .map(|p| read_text(p))
        .collect::<Result<_, _>>()?;
    let firsts: Vec<&[u8]> = files
        .iter()
        .map(|f| if held { &f[..split_point(f)] } else { &f[..] })
        .collect();
    let bpe = learn(&firsts, merges);
    let sizes: Vec<String> = train
        .iter()
        .zip(&firsts)
        .map(|(p, f)| match held {
            true => format!("{p} (its first 90%, {} bytes)", f.len()),
            false => format!("{p} ({} bytes)", f.len()),
        })
        .collect();
    println!(
        "learned: {} merges from {}",
        bpe.merges.len(),
        sizes.join(" and ")
    );
    println!(
        "vocabulary: {} pieces (256 bytes and {} merges)",
        bpe.vocabulary(),
        bpe.merges.len()
    );
    let first: Vec<String> = (256..bpe.vocabulary().min(266))
        .map(|t| bpe.show(t as u32))
        .collect();
    println!("the first merges: {}", first.join("  "));
    if let Some(path) = save {
        let lines: String = bpe
            .merges
            .iter()
            .map(|(a, b)| format!("{a} {b}\n"))
            .collect();
        std::fs::write(path, lines).map_err(|e| format!("{path}: {e}"))?;
        println!("wrote: {path}, {} merges", bpe.merges.len());
    }
    let cut: Vec<(Vec<u8>, String)> = texts
        .iter()
        .map(|p| text_of(p, held))
        .collect::<Result<_, _>>()?;
    let tail = |p: &&str| match held {
        true => format!("{} held-out", name(p)),
        false => name(p).to_string(),
    };
    let from: Vec<&str> = train.iter().map(|p| name(p)).collect();
    let tokenizer = format!(
        "(BPE, {} pieces, learned from {})",
        bpe.vocabulary(),
        from.join(" and ")
    );
    let mut slip = Vec::new();
    if show {
        for ((t, label), p) in cut.iter().zip(&texts) {
            let toks = bpe.cut(t);
            let shown: Vec<String> =
                toks.iter().map(|&k| bpe.show(k)).collect();
            let many = if toks.len() == 1 { "token" } else { "tokens" };
            println!("{label}: {} {many}", toks.len());
            println!("  {}", shown.join("|"));
            slip.push(format!("{} {many} for {}", toks.len(), tail(p)));
        }
    } else {
        for ((t, label), p) in cut.iter().zip(&texts) {
            let k = report(&bpe, label, t)?;
            let c = chars(t)?.len() as f64 / k as f64;
            slip.push(format!("{c:.3} characters a token on {}", tail(p)));
        }
        if sweep_ {
            sweep(&bpe, &cut)?;
        }
    }
    println!("Mitali's slip: {} {tokenizer}", slip.join(", "));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_most_frequent_pair_is_merged_first() {
        // "TO TOP STOP STOP": T then O comes 4 times, more than any pair
        let bpe = learn(&[b"TO TOP STOP STOP".as_slice()], 1);
        assert_eq!(bpe.merges, vec![(u32::from(b'T'), u32::from(b'O'))]);
        assert_eq!(bpe.pieces[256], b"TO".to_vec());
        assert_eq!(bpe.vocabulary(), 257);
    }

    #[test]
    fn cutting_gives_the_text_back() {
        let text = "MANY HAPPY RETURNS OF THE DAY तार तार".as_bytes();
        let bpe = learn(&[text], 20);
        let t = bpe.cut(text);
        assert!(t.len() < text.len());
        assert_eq!(bpe.join(&t), text);
    }

    #[test]
    fn a_hindi_letter_starts_with_the_same_two_bytes() {
        // तार तार: 224 164 comes three times a word, so it is merged first
        let bpe = learn(&["तार तार ".as_bytes()], 1);
        assert_eq!(bpe.merges, vec![(224, 164)]);
    }

    #[test]
    fn english_merges_leave_hindi_in_bytes() {
        let bpe = learn(&[b"the the then there".as_slice()], 10);
        assert_eq!(bpe.cut("तार".as_bytes()).len(), 9);
    }

    #[test]
    fn fewer_merges_are_the_start_of_more() {
        let text = b"STOP STOP TOP TO TODAY TODAY STOP".as_slice();
        let five = learn(&[text], 5);
        let two = learn(&[text], 2);
        assert_eq!(five.first(2).merges, two.merges);
    }

    #[test]
    fn a_vocabulary_of_4096_needs_12_bits() {
        assert!((bits_a_token(4096) - 12.0).abs() < 1e-12);
    }
}
