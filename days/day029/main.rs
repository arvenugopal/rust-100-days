// Day 029: Strings (String vs &str)
// String owns growable UTF-8 text; &str borrows it. Take &str in parameters,
// return String when you build new text. Strings can't be indexed by number,
// because a character may span several bytes.

/// Build a log line from parts.
pub fn log_line(level: &str, source: &str, msg: &str) -> String {
    let mut s = String::with_capacity(level.len() + source.len() + msg.len() + 4);
    s.push('[');
    s.push_str(&level.to_uppercase());
    s.push_str("] ");
    s += source; // `+=` appends a &str
    s.push_str(": ");
    s.push_str(msg);
    s
}

/// Mask all but the last 4 characters (works for multi-byte text too).
pub fn mask(secret: &str) -> String {
    let n = secret.chars().count();
    secret
        .chars()
        .enumerate()
        .map(|(i, c)| if i + 4 < n { '*' } else { c })
        .collect()
}

/// Turn "My First Post" into "my-first-post".
pub fn slug(name: &str) -> String {
    name.split_whitespace()
        .map(|w| w.to_lowercase())
        .collect::<Vec<_>>()
        .join("-")
}

/// Exercise: count words, ignoring case and punctuation; return them sorted by count then word.
pub fn word_counts(text: &str) -> Vec<(String, usize)> {
    let mut counts = std::collections::HashMap::new();
    for w in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        *counts.entry(w.to_lowercase()).or_insert(0) += 1;
    }
    let mut v: Vec<(String, usize)> = counts.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

fn main() {
    println!("{}", log_line("warn", "app", "disk almost full"));
    println!("{}", mask("mypassword1234"));
    println!("{}", mask("பாஸ்வேர்ட்"));
    println!("{}", slug("  My First Post "));
    let a = String::from("hello");
    let b = String::from(", world");
    let joined = a + &b; // `a` is moved; `b` is borrowed
    println!(
        "{joined}, starts with hello: {}",
        joined.starts_with("hello")
    );
    println!("{}", "ab".repeat(3));
    println!("{:?}", "a,b,,c".split(',').collect::<Vec<_>>());
    println!("{:?}", word_counts("The cat and the hat. THE end!"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_log_line() {
        assert_eq!(log_line("info", "h", "ok"), "[INFO] h: ok");
    }

    #[test]
    fn masks_by_character() {
        assert_eq!(mask("abcdefgh"), "****efgh");
        assert_eq!(mask("abc"), "abc");
        assert_eq!(mask("வணக்கம்").chars().count(), 7);
    }

    #[test]
    fn slugs() {
        assert_eq!(slug("  My First Post "), "my-first-post");
    }

    #[test]
    fn counts_words() {
        let c = word_counts("The cat and the hat. THE end!");
        assert_eq!(c[0], ("the".to_string(), 3));
        assert_eq!(c[1], ("and".to_string(), 1));
        assert_eq!(c.len(), 5);
    }
}
