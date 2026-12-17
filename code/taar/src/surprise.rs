//! The surprise meter (chapter 1): how much a message tells, in bits,
//! from how often it was seen among everything that was counted.
//!
//!   taar surprise --lines FILE        each different line is a message
//!   taar surprise --from TEXT FILE    each letter of FILE, with its
//!                                     share counted in TEXT

use std::path::Path;

/// The surprise of a message seen `seen` times among `total`, in bits:
/// the number of halvings from 1 down to its share, seen / total, which
/// is log₂(total / seen). A message never seen has no finite surprise.
pub fn surprise(seen: u64, total: u64) -> Option<f64> {
    if seen == 0 || seen > total {
        return None;
    }
    Some((total as f64 / seen as f64).log2())
}

/// Each different line of `text` (one message a line) and how many times
/// it was seen, the most seen first; ties keep the order they came in
/// (a stable sort).
pub fn count_messages(text: &str) -> Vec<(String, u64)> {
    let mut counts: Vec<(String, u64)> = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match counts.iter_mut().find(|(m, _)| m == line) {
            Some((_, n)) => *n += 1,
            None => counts.push((line.to_string(), 1)),
        }
    }
    counts.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    counts
}

/// How many times each byte comes in `text`, a and A counted as one:
/// telegrams were sent in capitals, so the meter reads in capitals.
pub fn count_letters(text: &[u8]) -> [u64; 256] {
    let mut seen = [0u64; 256];
    for &b in text {
        seen[b.to_ascii_uppercase() as usize] += 1;
    }
    seen
}

/// A letter as the meter prints it: the space and the line end by name.
fn show(b: u8) -> String {
    match b {
        b' ' => "space".to_string(),
        b'\n' => "newline".to_string(),
        b'!'..=b'~' => (b as char).to_string(),
        _ => format!("byte {b}"),
    }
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

/// `taar surprise --lines FILE`: every message of FILE with its surprise.
fn messages(path: &str) -> Result<(), String> {
    let bytes = read(path)?;
    let text = String::from_utf8(bytes)
        .map_err(|_| format!("{path}: not UTF-8 text"))?;
    let counts = count_messages(&text);
    let total: u64 = counts.iter().map(|(_, n)| n).sum();
    if total == 0 {
        return Err(format!("{path}: no messages (one a line)"));
    }
    println!("counted: {path}, {total} messages");
    println!("seen  share   one in  surprise     message");
    for (m, n) in &counts {
        let s = surprise(*n, total).unwrap_or(f64::NAN);
        let share = format!("{n}/{total}");
        let one_in = total as f64 / *n as f64;
        println!("{n:>4}  {share:<6} {one_in:>7.3}  {s:.3} bits   {m}");
    }
    println!(
        "Mitali's slip: surprise of each message, counted from {} \
         ({total} messages)",
        name(path)
    );
    Ok(())
}

/// `taar surprise --from TEXT FILE`: every letter of FILE, its share
/// counted in TEXT, and its surprise; then the bits of all of them.
fn letters(from: &str, path: &str) -> Result<(), String> {
    let text = read(from)?;
    let seen = count_letters(&text);
    let total = text.len() as u64;
    let mut msg = read(path)?;
    // an editor ends a file with a newline: it is not part of the message
    while msg.last().is_some_and(|b| *b == b'\n' || *b == b'\r') {
        msg.pop();
    }
    println!("counted: {from}, {total} bytes (a and A as one)");
    let shown = if path == "-" {
        "the keyboard or a pipe"
    } else {
        path
    };
    println!("message: {shown}, {} bytes", msg.len());
    println!("  #  letter       seen      one in  surprise");
    let (mut bits, mut never) = (0.0, 0);
    for (i, &b) in msg.iter().enumerate() {
        let u = b.to_ascii_uppercase();
        let n = seen[u as usize];
        let what = format!("{:>3}  {:<8} {n:>8}", i + 1, show(u));
        match surprise(n, total) {
            Some(s) => {
                bits += s;
                let one_in = total as f64 / n as f64;
                println!("{what}  {one_in:>10.3}  {s:.3} bits");
            }
            None => {
                never += 1;
                println!("{what}  never seen  no finite surprise");
            }
        }
    }
    let label = match Path::new(path).file_stem() {
        Some(s) if s == "telegram" => "The telegram",
        _ => "The message",
    };
    println!(
        "Mitali's slip: surprise letter by letter, counted from {} \
         ({total} bytes)",
        name(from)
    );
    if never > 0 {
        println!(
            "{label}: {} bytes, no finite number of bits: {never} of its \
             letters never seen in {}",
            msg.len(),
            name(from)
        );
    } else {
        let n = msg.len();
        println!("{label}: {n} bytes, {bits:.3} bits by these chances");
    }
    Ok(())
}

/// `taar surprise ...`
pub fn main(args: &[String]) -> Result<(), String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["--lines", file] => messages(file),
        ["--from", text, file] => letters(text, file),
        _ => Err("usage: taar surprise --lines FILE, or \
                  taar surprise --from TEXT FILE (FILE - reads the \
                  keyboard or a pipe)"
            .to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Option<f64>, b: f64) -> bool {
        a.is_some_and(|a| (a - b).abs() < 0.0005)
    }

    #[test]
    fn halvings() {
        // 8 equally likely greetings: 8 -> 4 -> 2 -> 1, three questions
        assert!(close(surprise(1, 8), 3.0));
        assert!(close(surprise(1, 2), 1.0)); // the IPL toss
        assert!(close(surprise(1, 6), 2.585)); // a die: between 2 and 3
        assert!(close(surprise(1, 26), 4.700)); // a letter of 26
    }

    #[test]
    fn extremes() {
        assert!(close(surprise(20, 20), 0.0)); // certain: tells nothing
        assert_eq!(surprise(0, 20), None); // never seen: no finite number
    }

    #[test]
    fn chances_multiply_surprises_add() {
        // 1/8 x 1/4 = 1/32, and 3 + 2 = 5 bits
        let both = surprise(1, 32).unwrap();
        let sum = surprise(1, 8).unwrap() + surprise(1, 4).unwrap();
        assert!((both - sum).abs() < 1e-12);
    }

    #[test]
    fn the_spike() {
        let spike = "ARRIVED SAFELY\nSEND MONEY\nARRIVED SAFELY\n\n";
        let c = count_messages(&spike.repeat(2));
        assert_eq!(c[0], ("ARRIVED SAFELY".to_string(), 4));
        assert_eq!(c[1], ("SEND MONEY".to_string(), 2));
        // Gopal dadu's day: 12 of 20 forms said ARRIVED SAFELY
        assert!(close(surprise(12, 20), 0.737));
        assert!(close(surprise(1, 20), 4.322));
    }

    #[test]
    fn capitals_and_small_letters_count_as_one() {
        let seen = count_letters(b"Dada dADA 15");
        assert_eq!(seen[b'D' as usize], 4);
        assert_eq!(seen[b'A' as usize], 4);
        assert_eq!(seen[b'a' as usize], 0);
        assert_eq!(seen[b' ' as usize], 2);
        assert_eq!(seen[b'5' as usize], 1);
    }
}
