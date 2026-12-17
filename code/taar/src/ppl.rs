//! What perplexity means (chapter 8): the bits a model spends on a text,
//! said as a number of equally likely choices. Bits a piece are the total
//! bits divided by the pieces the text was cut into; the perplexity is 2 to
//! the power of that. The same bits, cut into bytes, characters or words,
//! give three different perplexities; bits a byte stay one number.
//!
//!   taar ppl --order K [--capitals] [--held-out] [--show] BOOK TEXT
//!       chapter 6's model reads BOOK (its first 90% with --held-out), then
//!       stays fixed and prices TEXT (its last 10% with --held-out); the
//!       bits reported per byte, per character and per word
//!   taar ppl --orders K BOOK TEXT
//!       the same with --held-out, for 0 to K bytes known
//!   taar ppl --words BOOK TEXT
//!       a second model, cut into words: it counts BOOK's first 90% and
//!       prices TEXT's last 10%, word by word
//!   taar ppl --ppl P --bytes-a-piece B    (or --loss L in nats)
//!       a perplexity someone else printed, converted to bits a byte

use std::collections::HashMap;
use std::path::Path;

use crate::data::split_point;
use crate::entropy::chars;
use crate::model::Adaptive;
use crate::surprise::surprise;
use crate::xent::NATS_A_BIT;

/// The perplexity of `bits` bits a piece: as hard as choosing among this
/// many equally likely pieces. log₂ undone: 3 bits are 2^3 = 8 choices.
pub fn perplexity(bits: f64) -> f64 {
    2f64.powf(bits)
}

/// Bits a piece from a perplexity: the halvings from that many choices to
/// one, log₂ of it.
pub fn bits_of(perplexity: f64) -> f64 {
    perplexity.log2()
}

/// How many words a text has: runs of bytes that are not a space, a tab
/// or a line end, as `wc -w` counts them.
pub fn word_count(text: &[u8]) -> usize {
    text.split(|b| b.is_ascii_whitespace())
        .filter(|w| !w.is_empty())
        .count()
}

/// The text cut into words, each word with the spaces and line ends after
/// it, so that the pieces hold every byte. Spaces before the first word
/// go with it.
pub fn word_pieces(text: &[u8]) -> Vec<&[u8]> {
    let mut out: Vec<&[u8]> = Vec::new();
    let (mut start, mut word) = (0, false);
    for i in 1..text.len() {
        let gap = text[i - 1].is_ascii_whitespace();
        word |= !gap;
        if word && gap && !text[i].is_ascii_whitespace() {
            out.push(&text[start..i]);
            start = i;
        }
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

/// One way of cutting the text: its name, and how many pieces it gave.
pub struct Cut {
    pub name: &'static str,
    pub pieces: usize,
}

/// The same total of bits, divided three ways: bytes, characters, words.
pub fn cuts(text: &[u8]) -> Result<Vec<Cut>, String> {
    Ok(vec![
        Cut {
            name: "bytes",
            pieces: text.len(),
        },
        Cut {
            name: "characters",
            pieces: chars(text)?.len(),
        },
        Cut {
            name: "words",
            pieces: word_count(text),
        },
    ])
}

/// The surprise of each byte of `text`, in bits, by `model`'s chances
/// (chapter 6's model, fixed: it learns nothing from the text).
pub fn surprises(model: &Adaptive, text: &[u8]) -> Vec<f64> {
    (0..text.len())
        .map(|i| {
            let c = model.counts(&text[..i]);
            let total: u64 = c.iter().sum();
            surprise(c[text[i] as usize], total).expect("every byte")
        })
        .collect()
}

/// Bits a piece as the tables print them, to three decimals. The table's
/// perplexity is 2 to the power of this printed number, so that a reader's
/// own 2^x of the printed bits gives the printed perplexity.
pub fn printed(bits: f64) -> f64 {
    (bits * 1000.0).round() / 1000.0
}

/// A perplexity as the tables print it: two decimals below 1,000, whole
/// above.
pub fn show_ppl(p: f64) -> String {
    if p < 1000.0 {
        format!("{p:.2}")
    } else {
        format!("{p:.0}")
    }
}

/// The table: one total of bits, cut three ways.
fn table(bits: f64, n: usize, cuts: &[Cut]) {
    println!("cut into       pieces  bytes a piece  bits a piece  perplexity");
    for c in cuts {
        let b = bits / c.pieces as f64;
        println!(
            "{:<10} {:>10}  {:>13.3}  {b:>12.3}  {:>10}",
            c.name,
            c.pieces,
            n as f64 / c.pieces as f64,
            show_ppl(perplexity(printed(b)))
        );
    }
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

fn name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map_or(path.to_string(), |n| n.to_string_lossy().into_owned())
}

/// The book's part a model reads and the text's part it is priced on.
fn parts(
    book: &str,
    path: &str,
    held_out: bool,
    capitals: bool,
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let mut b = read(book)?;
    let mut t = read(path)?;
    if held_out {
        b.truncate(split_point(&b));
        t = t[split_point(&t)..].to_vec();
    } else if t.iter().filter(|&&c| c == b'\n').count() <= 1 {
        // a message of one line (the telegram): the newline an editor ends
        // the file with is not part of it; a longer text keeps every byte,
        // as `taar xent` does
        while t.last().is_some_and(|c| *c == b'\n' || *c == b'\r') {
            t.pop();
        }
    }
    if capitals {
        b.make_ascii_uppercase();
        t.make_ascii_uppercase();
    }
    if t.is_empty() {
        return Err(format!("{path}: nothing to price"));
    }
    Ok((b, t))
}

fn known(k: usize) -> String {
    match k {
        0 => "no bytes known".to_string(),
        1 => "up to 1 byte known".to_string(),
        _ => format!("up to {k} bytes known"),
    }
}

/// `taar ppl --order K [--capitals] [--held-out] [--show] BOOK TEXT`
fn one(
    k: usize,
    capitals: bool,
    held_out: bool,
    show: bool,
    book: &str,
    path: &str,
) -> Result<(), String> {
    let (b, t) = parts(book, path, held_out, capitals)?;
    let mut model = Adaptive::new(k);
    model.read(&b);
    let caps = if capitals { ", a and A as one" } else { "" };
    println!(
        "model: chapter 6's, {}, after reading {book}{}{caps}, {} bytes; fixed",
        known(k),
        if held_out { " (its first 90%)" } else { "" },
        b.len()
    );
    println!(
        "text: {path}{}, {} bytes",
        if held_out {
            " (its last 10%, the held-out text)"
        } else {
            ""
        },
        t.len()
    );
    let s = surprises(&model, &t);
    let bits: f64 = s.iter().sum();
    let x = bits / t.len() as f64;
    println!(
        "the surprises add to {bits:.3} bits: {x:.3} bits a byte, {:.3} nats \
         (the cross-entropy)",
        x * NATS_A_BIT
    );
    if show {
        println!("  #  word                bytes  bits");
        let mut at = 0;
        for (i, w) in word_pieces(&t).iter().enumerate() {
            let wb: f64 = s[at..at + w.len()].iter().sum();
            at += w.len();
            let shown = String::from_utf8_lossy(w).replace([' ', '\n'], "_");
            println!("{:>3}  {shown:<18} {:>5}  {wb:>7.3}", i + 1, w.len());
        }
    }
    let c = cuts(&t)?;
    table(bits, t.len(), &c);
    let p: Vec<String> = c
        .iter()
        .map(|c| {
            let one = c.name.trim_end_matches('s');
            format!(
                "{} a {one}",
                show_ppl(perplexity(printed(bits / c.pieces as f64)))
            )
        })
        .collect();
    println!(
        "Mitali's slip: perplexity {} (the same {bits:.3} bits), {}{}, {} \
         bytes",
        p.join(", "),
        name(path),
        if held_out { " held-out" } else { "" },
        t.len()
    );
    Ok(())
}

/// `taar ppl --orders K BOOK TEXT`: held-out, for 0 to K bytes known.
fn orders(k: usize, book: &str, path: &str) -> Result<(), String> {
    let (b, t) = parts(book, path, true, false)?;
    let c = cuts(&t)?;
    println!(
        "models: chapter 6's, each read {book} (its first 90%), {} bytes, then \
         fixed",
        b.len()
    );
    println!(
        "text: {path} (its last 10%), {} bytes, {} characters, {} words",
        t.len(),
        c[1].pieces,
        c[2].pieces
    );
    println!("known  bits a byte  perplexity: a byte  a character      a word");
    let mut best = (f64::MAX, 0);
    for o in 0..=k {
        let mut model = Adaptive::new(o);
        model.read(&b);
        let bits: f64 = surprises(&model, &t).iter().sum();
        let x = bits / t.len() as f64;
        if x < best.0 {
            best = (x, o);
        }
        println!(
            "{o:>5}  {x:>11.3}  {:>18}  {:>11}  {:>10}",
            show_ppl(perplexity(printed(x))),
            show_ppl(perplexity(printed(bits / c[1].pieces as f64))),
            show_ppl(perplexity(printed(bits / c[2].pieces as f64)))
        );
    }
    println!(
        "Mitali's slip: perplexity {} a byte at {} known, the lowest of 0 to \
         {k} ({:.3} bits a byte), {} held-out, {} bytes",
        show_ppl(perplexity(printed(best.0))),
        if best.1 == 1 {
            "1 byte".to_string()
        } else {
            format!("{} bytes", best.1)
        },
        best.0,
        name(path),
        t.len()
    );
    Ok(())
}

/// Is this character part of a word? Letters and figures of any script,
/// and every sign of the Devanagari block (its vowel signs belong to the
/// letter before them) except its two full stops, । and ॥.
fn letter(c: char) -> bool {
    c.is_alphanumeric()
        || (('\u{0900}'..='\u{097F}').contains(&c)
            && c != '\u{0964}'
            && c != '\u{0965}')
}

/// The word model's tokens: a run of letters and figures is one token;
/// every other character (a space, a comma, a quotation mark, a line end)
/// is a token of its own.
pub fn word_tokens(text: &[u8]) -> Result<Vec<&[u8]>, String> {
    let s = std::str::from_utf8(text)
        .map_err(|e| format!("not UTF-8 text: {e}"))?;
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for (i, c) in s.char_indices() {
        if letter(c) {
            start.get_or_insert(i);
        } else {
            if let Some(st) = start.take() {
                out.push(&text[st..i]);
            }
            out.push(&text[i..i + c.len_utf8()]);
        }
    }
    if let Some(st) = start {
        out.push(&text[st..]);
    }
    Ok(out)
}

/// The word model: chapter 2's counting, with tokens in place of bytes,
/// and chapter 6's escape for a token it never counted. The escape's part
/// spells the new token out byte by byte, then an end mark, by the
/// training text's byte counts (1 added to each, so none is impossible).
pub struct Words {
    counts: HashMap<Vec<u8>, u64>,
    total: u64,
    spell: Vec<u64>,
    spell_total: u64,
}

impl Words {
    /// Count the tokens of a training text.
    pub fn count(tokens: &[&[u8]]) -> Words {
        let mut counts: HashMap<Vec<u8>, u64> = HashMap::new();
        let mut spell = vec![1u64; 257];
        for t in tokens {
            *counts.entry(t.to_vec()).or_default() += 1;
            for &b in *t {
                spell[b as usize] += 1;
            }
            spell[256] += 1; // the end mark, once a token
        }
        let spell_total = spell.iter().sum();
        Words {
            total: tokens.len() as u64,
            counts,
            spell,
            spell_total,
        }
    }

    /// How many different tokens the training text had.
    pub fn kinds(&self) -> usize {
        self.counts.len()
    }

    /// A token's surprise in bits, and whether it was new. A counted token
    /// gets count / (total + kinds); a new one the escape, kinds / (total +
    /// kinds), times the chance of its spelling.
    pub fn bits(&self, token: &[u8]) -> (f64, bool) {
        let line = self.total + self.counts.len() as u64;
        match self.counts.get(token) {
            Some(&c) => (surprise(c, line).expect("counted"), false),
            None => {
                let mut b = surprise(self.counts.len() as u64, line)
                    .expect("an escape");
                for &x in token {
                    b += surprise(self.spell[x as usize], self.spell_total)
                        .expect("1 added");
                }
                b += surprise(self.spell[256], self.spell_total)
                    .expect("1 added");
                (b, true)
            }
        }
    }
}

/// `taar ppl --words BOOK TEXT`
fn words(book: &str, path: &str) -> Result<(), String> {
    let (b, t) = parts(book, path, true, false)?;
    let train = word_tokens(&b)?;
    let model = Words::count(&train);
    println!(
        "model: words counted in {book} (its first 90%), {} bytes: {} tokens, \
         {} different; fixed",
        b.len(),
        train.len(),
        model.kinds()
    );
    let toks = word_tokens(&t)?;
    let mut bits = 0.0;
    let mut new = 0;
    for tok in &toks {
        let (x, n) = model.bits(tok);
        bits += x;
        new += n as usize;
    }
    let n = t.len();
    println!(
        "text: {path} (its last 10%, the held-out text), {n} bytes, {} tokens, \
         {} words",
        toks.len(),
        word_count(&t)
    );
    println!(
        "new tokens, spelled out after the escape: {new} of {}",
        toks.len()
    );
    println!("the surprises add to {bits:.3} bits");
    println!("cut into       pieces  bytes a piece  bits a piece  perplexity");
    let rows = [
        ("tokens", toks.len()),
        ("bytes", n),
        ("words", word_count(&t)),
    ];
    for (what, pieces) in rows {
        let x = bits / pieces as f64;
        println!(
            "{what:<10} {pieces:>10}  {:>13.3}  {x:>12.3}  {:>10}",
            n as f64 / pieces as f64,
            show_ppl(perplexity(printed(x)))
        );
    }
    println!(
        "Mitali's slip: perplexity {} a token, {:.3} bits a byte (perplexity \
         {} a byte), the word model, {} held-out, {n} bytes",
        show_ppl(perplexity(printed(bits / toks.len() as f64))),
        bits / n as f64,
        show_ppl(perplexity(printed(bits / n as f64))),
        name(path)
    );
    Ok(())
}

/// `taar ppl --ppl P --bytes-a-piece B` (or `--loss L`): someone else's
/// number, converted.
fn convert(
    ppl: Option<f64>,
    loss: Option<f64>,
    bytes: f64,
) -> Result<(), String> {
    if bytes <= 0.0 {
        return Err("bytes a piece must be more than 0".into());
    }
    let x = match (ppl, loss) {
        (Some(p), None) if p >= 1.0 => {
            println!("perplexity: {p:.3} a piece");
            let x = bits_of(p);
            println!("bits a piece: log₂ {p:.3} = {x:.3}");
            println!(
                "loss: {x:.3} × {NATS_A_BIT:.4} = {:.3} nats a piece",
                x * NATS_A_BIT
            );
            x
        }
        (None, Some(l)) if l >= 0.0 => {
            println!("loss: {l:.3} nats a piece");
            let x = l / NATS_A_BIT;
            println!("bits a piece: {l:.3} / {NATS_A_BIT:.4} = {x:.3}");
            println!(
                "perplexity: 2^{x:.3} = {} a piece",
                show_ppl(perplexity(printed(x)))
            );
            x
        }
        _ => return Err("a perplexity is at least 1, a loss at least 0".into()),
    };
    let y = x / bytes;
    println!("bytes a piece: {bytes:.3}");
    println!("bits a byte: {x:.3} / {bytes:.3} = {y:.3}");
    println!(
        "perplexity a byte: 2^{y:.3} = {}",
        show_ppl(perplexity(printed(y)))
    );
    println!(
        "Mitali's slip: {y:.3} bits a byte, from {x:.3} bits a piece and \
         {bytes:.3} bytes a piece"
    );
    Ok(())
}

fn number(s: &str, what: &str) -> Result<f64, String> {
    s.parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or(format!("{what}: not a number: {s}"))
}

fn order(k: &str) -> Result<usize, String> {
    match k.parse::<usize>() {
        Ok(k) if k <= crate::context::MAX_ORDER => Ok(k),
        _ => Err(format!(
            "give the order as a number from 0 to {}",
            crate::context::MAX_ORDER
        )),
    }
}

/// `taar ppl ...`
pub fn main(args: &[String]) -> Result<(), String> {
    let mut a: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut take = |flag: &str| -> bool {
        match a.iter().position(|x| *x == flag) {
            Some(i) => {
                a.remove(i);
                true
            }
            None => false,
        }
    };
    let held = take("--held-out");
    let caps = take("--capitals");
    let show = take("--show");
    let words_ = take("--words");
    let plain = |s: &str| !s.starts_with("--");
    let usage = || {
        "usage: taar ppl --order K [--capitals] [--held-out] [--show] BOOK \
         TEXT, taar ppl --orders K BOOK TEXT, taar ppl --words BOOK TEXT, or \
         taar ppl --ppl P | --loss L --bytes-a-piece B"
            .to_string()
    };
    match a.as_slice() {
        ["--order", k, b, t] if plain(b) && plain(t) && !words_ => {
            one(order(k)?, caps, held, show, b, t)
        }
        ["--orders", k, b, t]
            if plain(b) && plain(t) && !caps && !show && !words_ =>
        {
            orders(order(k)?, b, t)
        }
        [b, t] if words_ && plain(b) && plain(t) && !caps && !show => {
            words(b, t)
        }
        ["--ppl", p, "--bytes-a-piece", n]
        | ["--bytes-a-piece", n, "--ppl", p] => convert(
            Some(number(p, "--ppl")?),
            None,
            number(n, "--bytes-a-piece")?,
        ),
        ["--loss", l, "--bytes-a-piece", n]
        | ["--bytes-a-piece", n, "--loss", l] => convert(
            None,
            Some(number(l, "--loss")?),
            number(n, "--bytes-a-piece")?,
        ),
        _ => Err(usage()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.0005
    }

    #[test]
    fn equally_likely_choices_are_their_own_perplexity() {
        // 8 greetings, 3 bits; 43 messages on the wall, log₂ 43 bits
        assert!(close(perplexity(3.0), 8.0));
        assert!(close(perplexity(bits_of(43.0)), 43.0));
        assert!(close(perplexity(0.0), 1.0)); // certain: one choice
    }

    #[test]
    fn the_spike_is_fewer_choices_than_its_messages() {
        // 1.671 bits a form (chapter 2): as hard as 3.18 equal forms, not 5
        let h = crate::entropy::entropy(&[12, 4, 2, 1, 1]);
        assert!((perplexity(h) - 3.185).abs() < 0.001);
        assert!(perplexity(h) < 5.0);
    }

    #[test]
    fn a_model_that_read_nothing_is_256_choices_a_byte() {
        let m = Adaptive::new(0);
        let s = surprises(&m, b"MANY HAPPY RETURNS");
        let x = s.iter().sum::<f64>() / s.len() as f64;
        assert!(close(perplexity(x), 256.0));
    }

    #[test]
    fn a_perplexity_converts_by_a_power_not_a_product() {
        // 2 bits a byte, 5 bytes a word: 10 bits a word
        let (byte, word) = (perplexity(2.0), perplexity(10.0));
        assert!(close(byte, 4.0));
        assert!(close(word, 1024.0));
        assert!(close(byte.powf(5.0), word));
    }

    #[test]
    fn words_are_counted_as_wc_counts_them() {
        let t = b"MANY HAPPY RETURNS  OF\nTHE DAY ";
        assert_eq!(word_count(t), 6);
        let p = word_pieces(t);
        assert_eq!(p.len(), 6);
        assert_eq!(p[2], b"RETURNS  ");
        assert_eq!(p.concat(), t.to_vec()); // every byte in a piece
        assert_eq!(word_count("तार भेजो।".as_bytes()), 2);
    }

    #[test]
    fn the_word_model_cuts_letters_from_the_rest() {
        let t = word_tokens("STOP 15, तार।".as_bytes()).unwrap();
        let shown: Vec<String> = t
            .iter()
            .map(|x| String::from_utf8_lossy(x).into())
            .collect();
        assert_eq!(shown, ["STOP", " ", "15", ",", " ", "तार", "।"]);
    }

    #[test]
    fn the_word_model_prices_what_it_counted_and_spells_the_rest() {
        let train = word_tokens(b"A B A A").unwrap(); // A 3, space 3, B 1
        let m = Words::count(&train);
        assert_eq!(m.kinds(), 3);
        // 7 tokens, 3 kinds: A is 3 of 10
        assert!(close(m.bits(b"A").0, (10.0f64 / 3.0).log2()));
        let (x, new) = m.bits(b"C");
        assert!(new);
        // the escape (3 of 10), then C and the end mark by the spelling
        assert!(x > (10.0f64 / 3.0).log2());
    }
}
