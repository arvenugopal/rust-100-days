// Day 013: String Slices (&str)
// A &str is a borrowed view into UTF-8 text: a pointer and a length. String
// literals are &str. Slicing uses byte ranges, which must land on character
// boundaries, so prefer methods like split, find and trim over raw indexes.

/// The first whitespace-separated word, as a slice of the input (no allocation).
pub fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(i) => &s[..i],
        None => s,
    }
}

/// Split "key=value" into two slices.
pub fn key_value(line: &str) -> Option<(&str, &str)> {
    let (k, v) = line.split_once('=')?;
    Some((k.trim(), v.trim()))
}

/// Exercise: domain part of an email address, as a slice.
pub fn email_domain(email: &str) -> Option<&str> {
    let at = email.rfind('@')?;
    let domain = &email[at + 1..];
    if domain.is_empty() {
        None
    } else {
        Some(domain)
    }
}

fn main() {
    let cmd = String::from("hello rust world");
    let w = first_word(&cmd); // &String coerces to &str
    println!("first word: {w}");
    println!("literal works too: {}", first_word("cargo build"));

    println!("{:?}", key_value(" theme = dark "));
    println!("{:?}", email_domain("support@example.com"));

    let city = "Chennai";
    println!("bytes {} chars {}", city.len(), city.chars().count());
    let tamil = "வணக்கம்";
    println!("bytes {} chars {}", tamil.len(), tamil.chars().count());
    // &tamil[0..1] would panic: byte 1 is in the middle of a character.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_words() {
        assert_eq!(first_word("hello rust world"), "hello");
        assert_eq!(first_word("ls"), "ls");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn key_values() {
        assert_eq!(key_value(" theme = dark "), Some(("theme", "dark")));
        assert_eq!(key_value("no equals"), None);
    }

    #[test]
    fn email_domains() {
        assert_eq!(email_domain("support@example.com"), Some("example.com"));
        assert_eq!(email_domain("bad"), None);
        assert_eq!(email_domain("bad@"), None);
    }
}
