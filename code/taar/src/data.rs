//! The book's two texts, and the one rule that splits each into the part a
//! model learns from and the part it is tested on (code/data/README.md).
//!
//! code/data/fetch.sh downloads and cleans them:
//!   english.txt  Pride and Prejudice (Austen, 1813), Project Gutenberg #1342
//!   hindi.txt    सेवासदन (Premchand, 1919), Hindi Wikisource

use std::path::PathBuf;

/// Where the texts live: $TAAR_DATA if set, else code/data in this
/// checkout (found from the folder cargo was run in, or from where this
/// crate was built).
pub fn dir() -> PathBuf {
    if let Some(d) = std::env::var_os("TAAR_DATA") {
        return PathBuf::from(d);
    }
    for d in ["data", "code/data"] {
        let p = PathBuf::from(d);
        if p.join("fetch.sh").is_file() {
            return p;
        }
    }
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../data"))
}

/// Read one of the texts by name ("english" or "hindi") as bytes.
pub fn load(name: &str) -> Result<Vec<u8>, String> {
    let path = dir().join(format!("{name}.txt"));
    std::fs::read(&path).map_err(|e| {
        format!("{}: {e} (run: sh code/data/fetch.sh)", path.display())
    })
}

/// The held-out split: the first 90% of the bytes to learn from, the last
/// 10% to test on. The split is at byte n * 9 / 10 (rounded down), moved
/// forward to the start of the next UTF-8 character so that no character
/// is cut in two (English never moves; Hindi moves by at most 2 bytes).
pub fn split_point(text: &[u8]) -> usize {
    let mut s = text.len() * 9 / 10;
    // a byte 10xxxxxx continues a character; step past them
    while s < text.len() && text[s] & 0b1100_0000 == 0b1000_0000 {
        s += 1;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::split_point;

    #[test]
    fn split_is_ninety_percent() {
        assert_eq!(split_point(&[b'a'; 100]), 90);
        assert_eq!(split_point(&[b'a'; 737_914]), 664_122);
    }

    #[test]
    fn split_never_cuts_a_character() {
        // "क" is 3 bytes: E0 A4 95; 10 of them are 30 bytes, 90% is 27,
        // which is the start of the tenth character
        let t = "क".repeat(10);
        assert_eq!(split_point(t.as_bytes()), 27);
        let t = format!("ab{}", "क".repeat(10)); // 32 bytes, 90% is 28
        assert_eq!(split_point(t.as_bytes()), 29);
    }
}
