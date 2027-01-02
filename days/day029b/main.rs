// Day 029b (bonus): Unicode: Bytes, Chars and What People See
// A String is UTF-8 bytes. One char can be 1 to 4 bytes, and one visible
// letter can be several chars. Count, slice and reverse with that in mind.

/// Is this char a combining mark that attaches to the letter before it?
/// This covers common ranges only; real code uses the unicode-segmentation crate.
pub fn is_combining(c: char) -> bool {
    matches!(c as u32,
        0x0300..=0x036F      // accents for Latin, Greek, Cyrillic
        | 0x0900..=0x0903    // Devanagari signs
        | 0x093A..=0x094F    // Devanagari vowel signs and virama
        | 0x0B82             // Tamil anusvara
        | 0x0BBE..=0x0BCD    // Tamil vowel signs and pulli
        | 0x0BD7             // Tamil length mark
        | 0xFE0F             // emoji presentation selector
    )
}

/// Split text into visible letters: a base char plus any combining marks.
pub fn graphemes(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in text.chars() {
        match out.last_mut() {
            Some(last) if is_combining(c) => last.push(c),
            _ => out.push(c.to_string()),
        }
    }
    out
}

/// (bytes, chars, graphemes) for a piece of text.
pub fn describe(text: &str) -> (usize, usize, usize) {
    (text.len(), text.chars().count(), graphemes(text).len())
}

/// Exercise: the first `n` characters, never splitting one.
pub fn truncate_chars(text: &str, n: usize) -> &str {
    match text.char_indices().nth(n) {
        Some((byte_pos, _)) => &text[..byte_pos],
        None => text,
    }
}

/// A byte-range slice that returns None instead of panicking.
pub fn safe_slice(text: &str, start: usize, end: usize) -> Option<&str> {
    text.get(start..end)
}

/// Reverse text letter by letter, keeping accents and vowel signs attached.
pub fn reverse_graphemes(text: &str) -> String {
    graphemes(text).into_iter().rev().collect()
}

fn main() {
    for word in ["cat", "café", "தமிழ்", "नमस्ते", "😀"] {
        let (bytes, chars, seen) = describe(word);
        println!("{word:<8} bytes {bytes:>2}  chars {chars}  letters {seen}");
    }

    for (pos, c) in "café".char_indices() {
        println!(
            "  byte {pos}: {c:?} (U+{:04X}, {} bytes)",
            c as u32,
            c.len_utf8()
        );
    }

    println!(
        "truncate_chars(\"café au lait\", 4) = {:?}",
        truncate_chars("café au lait", 4)
    );
    println!(
        "safe_slice(\"café\", 0, 4) = {:?}",
        safe_slice("café", 0, 4)
    );
    println!(
        "safe_slice(\"café\", 0, 5) = {:?}",
        safe_slice("café", 0, 5)
    );

    let decomposed = "cafe\u{301}"; // e + combining acute accent
    println!(
        "plain reverse:    {}",
        decomposed.chars().rev().collect::<String>()
    );
    println!("grapheme reverse: {}", reverse_graphemes(decomposed));

    println!("ß uppercased is {:?}", "ß".to_uppercase());
    let bad = vec![b'h', b'i', 0xFF];
    println!(
        "from_utf8 on bad bytes: {:?}",
        String::from_utf8(bad.clone()).is_err()
    );
    println!("lossy: {}", String::from_utf8_lossy(&bad));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_chars_letters() {
        assert_eq!(describe("cat"), (3, 3, 3));
        assert_eq!(describe("café"), (5, 4, 4));
        assert_eq!(describe("தமிழ்"), (15, 5, 3));
        assert_eq!(describe("😀"), (4, 1, 1));
    }

    #[test]
    fn truncates_on_char_boundaries() {
        assert_eq!(truncate_chars("café au lait", 4), "café");
        assert_eq!(truncate_chars("தமிழ்", 2), "தம");
        assert_eq!(truncate_chars("hi", 10), "hi");
        assert_eq!(truncate_chars("", 3), "");
    }

    #[test]
    fn slicing_never_panics() {
        assert_eq!(safe_slice("café", 0, 3), Some("caf"));
        assert_eq!(safe_slice("café", 0, 4), None); // inside é
        assert_eq!(safe_slice("café", 0, 5), Some("café"));
        assert_eq!(safe_slice("abc", 2, 10), None);
    }

    #[test]
    fn reverse_keeps_accents_attached() {
        let word = "cafe\u{301}";
        assert_eq!(reverse_graphemes(word), "e\u{301}fac");
        assert_eq!(reverse_graphemes("தமிழ்"), "ழ்மித");
    }

    #[test]
    fn case_can_change_length() {
        assert_eq!("ß".to_uppercase(), "SS");
        assert!(String::from_utf8(vec![0xFF]).is_err());
    }
}
