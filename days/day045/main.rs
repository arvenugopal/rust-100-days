//! Day 045: Doc tests
//! Code blocks in `///` comments are compiled and run as tests by `cargo test`
//! (or by `rustdoc --test`, see the README), so examples stay correct.

/// Turns a title into a lowercase, dash-separated slug.
///
/// # Examples
///
/// ```
/// assert_eq!(day045::slugify("My First Post"), "my-first-post");
/// assert_eq!(day045::slugify("  Rust   & You "), "rust-you");
/// ```
pub fn slugify(title: &str) -> String {
    title
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect::<Vec<_>>()
        .join("-")
}

/// Counts words separated by whitespace.
///
/// # Examples
///
/// ```
/// use day045::word_count;
/// assert_eq!(word_count("one two  three"), 3);
/// assert_eq!(word_count(""), 0);
/// ```
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Keeps a value inside 0..=100.
///
/// # Examples
///
/// ```
/// # use day045::clamp_percent; // hidden in the docs, but still runs
/// assert_eq!(clamp_percent(-5), 0);
/// assert_eq!(clamp_percent(42), 42);
/// assert_eq!(clamp_percent(250), 100);
/// ```
pub fn clamp_percent(value: i32) -> i32 {
    value.clamp(0, 100)
}

fn main() {
    println!("{}", slugify("Hello, World!"));
    println!("{}", word_count("doc tests keep examples honest"));
    println!("{}", clamp_percent(130));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_handles_punctuation() {
        assert_eq!(slugify("Hello, World!"), "hello-world");
        assert_eq!(slugify("!!!"), "");
    }

    #[test]
    fn word_count_ignores_extra_spaces() {
        assert_eq!(word_count("  a  b "), 2);
    }

    #[test]
    fn clamp_keeps_range() {
        assert_eq!(clamp_percent(100), 100);
        assert_eq!(clamp_percent(0), 0);
    }
}
