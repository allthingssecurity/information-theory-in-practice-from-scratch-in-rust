//! Rohan's shortcut (chapter 5): the number line in f64, the floating-point
//! numbers every computer has, with no whole numbers and no digits written
//! along the way. The telegram, coded by the novel's letter counts (a and A
//! as one), then read back the same way.
//!
//!   cargo run -q --release --example ch05_floats   (from code/)

fn main() -> Result<(), String> {
    let novel = taar::data::load("english")?;
    let counts = taar::surprise::count_letters(&novel);
    let total = novel.len() as f64;
    // where each letter's stretch starts, as a share of the line
    let mut start = [0.0f64; 257];
    for b in 0..256 {
        start[b + 1] = start[b] + counts[b] as f64 / total;
    }
    let path = "ch01-the-price-of-a-word/telegram.txt";
    let telegram = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let telegram = telegram.trim_ascii_end();

    // encode: cut the stretch [low, low + width) by each letter's share
    let (mut low, mut width) = (0.0f64, 1.0f64);
    for &b in telegram {
        let b = b.to_ascii_uppercase() as usize;
        low += width * start[b];
        width *= start[b + 1] - start[b];
    }
    let point = low + width / 2.0; // one number inside the last stretch
    println!("coded: the telegram's 63 letters as one f64 number");
    println!("the last stretch: from {low:e}, width {width:e}");
    println!("the number sent: {point:e}");

    // decode: find the stretch that holds the number, zoom into it
    let (mut low, mut width) = (0.0f64, 1.0f64);
    let mut back = Vec::new();
    for _ in 0..telegram.len() {
        let at = (point - low) / width; // where the number sits, 0 to 1
        let b = (0..256).rfind(|&b| start[b] <= at && counts[b] > 0);
        let b = b.unwrap_or(0);
        back.push(b as u8);
        low += width * start[b];
        width *= start[b + 1] - start[b];
    }
    println!("the telegram: {}", shown(telegram));
    println!("read back:    {}", shown(&back));
    match telegram.iter().zip(&back).position(|(a, b)| a != b) {
        Some(i) => println!(
            "read back: differs from the telegram from letter {} on",
            i + 1
        ),
        None => println!("read back: the same as the telegram"),
    }
    Ok(())
}

/// Letters as they print: a byte that is not a printable letter as a dot.
fn shown(text: &[u8]) -> String {
    text.iter()
        .map(|&b| {
            if (b' '..=b'~').contains(&b) {
                b as char
            } else {
                '.'
            }
        })
        .collect()
}
