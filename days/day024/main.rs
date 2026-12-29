// Day 024: Paths & use
// A path names an item: `std::collections::HashMap`, `crate::config::load`,
// `super::helper`. `use` brings a path into scope so you can write the short name.

use std::collections::{BTreeMap, HashMap}; // nested import
use std::fmt::Write as _; // import a trait only for its methods
use std::io::Result as IoResult; // rename with `as`

pub mod config {
    pub const DEFAULT_PAGE_SIZE: u32 = 20;

    pub mod parse {
        // super:: goes up one module; crate:: starts at the crate root.
        use super::DEFAULT_PAGE_SIZE;

        pub fn page_size(text: &str) -> u32 {
            text.trim().parse().unwrap_or(DEFAULT_PAGE_SIZE)
        }

        pub fn page_size_via_crate_path(text: &str) -> u32 {
            text.trim()
                .parse()
                .unwrap_or(crate::config::DEFAULT_PAGE_SIZE)
        }
    }

    // Re-export: callers can write config::page_size instead of config::parse::page_size.
    pub use parse::page_size;
}

use config::page_size; // the re-exported name

/// Count books per author, sorted by author (BTreeMap keeps keys ordered).
pub fn books_by_author(pairs: &[(&str, &str)]) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for (author, _book) in pairs {
        *m.entry(author.to_string()).or_insert(0) += 1;
    }
    m
}

/// Exercise: render a HashMap of settings as sorted "key=value" lines using `write!`.
pub fn render(settings: &HashMap<&str, String>) -> String {
    let mut keys: Vec<&&str> = settings.keys().collect();
    keys.sort();
    let mut out = String::new();
    for k in keys {
        let _ = writeln!(out, "{k}={}", settings[*k]);
    }
    out
}

pub fn not_really_io() -> IoResult<u32> {
    Ok(page_size("50"))
}

fn main() {
    println!("page size {}", page_size("50"));
    println!("default {}", config::parse::page_size("oops"));
    println!("same {}", config::parse::page_size_via_crate_path(""));
    println!(
        "{:?}",
        books_by_author(&[
            ("Kalki", "Ponniyin Selvan"),
            ("Austen", "Emma"),
            ("Kalki", "Sivagamiyin Sabatham")
        ])
    );
    let mut s = HashMap::new();
    s.insert("theme", "dark".to_string());
    s.insert("language", "ta".to_string());
    print!("{}", render(&s));
    println!("{:?}", not_really_io());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_reach_the_same_item() {
        assert_eq!(page_size("10"), 10);
        assert_eq!(config::parse::page_size("x"), config::DEFAULT_PAGE_SIZE);
        assert_eq!(config::parse::page_size_via_crate_path("x"), 20);
    }

    #[test]
    fn counts_sorted() {
        let m = books_by_author(&[("b", "x"), ("a", "y"), ("b", "z")]);
        let keys: Vec<&String> = m.keys().collect();
        assert_eq!(keys, ["a", "b"]);
        assert_eq!(m["b"], 2);
    }

    #[test]
    fn renders_sorted() {
        let mut s = HashMap::new();
        s.insert("b", "2".to_string());
        s.insert("a", "1".to_string());
        assert_eq!(render(&s), "a=1\nb=2\n");
    }
}
