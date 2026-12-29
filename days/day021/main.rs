// Day 021: Option<T> & Some/None
// Option<T> is how Rust says "maybe there's a value". There is no null: if a
// function can come back empty, its return type says so and the caller must deal with it.

use std::collections::HashMap;

/// Look up a phone number. Unknown names give None.
pub fn phone_of<'a>(book: &'a HashMap<&str, &str>, name: &str) -> Option<&'a str> {
    book.get(name).copied()
}

/// Parse "age: 30" style lines. Anything else, or an age over 150, is None.
pub fn parse_age(line: &str) -> Option<u32> {
    let rest = line.trim().strip_prefix("age:")?; // ? on Option returns None early
    let age: u32 = rest.trim().parse().ok()?; // .ok() turns Result into Option
    if age <= 150 {
        Some(age)
    } else {
        None
    }
}

/// Combinators instead of match: and_then, filter, unwrap_or.
pub fn page_size_or_default(text: Option<&str>) -> u32 {
    text.and_then(|t| t.parse::<u32>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(20)
}

/// Exercise: the first valid age in a block of text, plus how many lines were valid ages.
pub fn first_and_count(text: &str) -> (Option<u32>, usize) {
    let ages: Vec<u32> = text.lines().filter_map(parse_age).collect();
    (ages.first().copied(), ages.len())
}

fn main() {
    let mut book = HashMap::new();
    book.insert("Asha", "98400 12345");
    match phone_of(&book, "Asha") {
        Some(p) => println!("Asha: {p}"),
        None => println!("Asha not found"),
    }
    println!("Ravi -> {:?}", phone_of(&book, "Ravi"));

    for line in ["age: 30", "age: 200", "name: Asha", "age: x"] {
        println!("{line:?} -> {:?}", parse_age(line));
    }
    println!("page size {}", page_size_or_default(Some("50")));
    println!("page size {}", page_size_or_default(None));
    println!(
        "{:?}",
        first_and_count("age: 30\nname: x\nage: 41\nage: 999")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookups() {
        let mut book = HashMap::new();
        book.insert("a", "1");
        assert_eq!(phone_of(&book, "a"), Some("1"));
        assert_eq!(phone_of(&book, "b"), None);
    }

    #[test]
    fn age_lines() {
        assert_eq!(parse_age("age: 30"), Some(30));
        assert_eq!(parse_age("  age:150 "), Some(150));
        assert_eq!(parse_age("age: 151"), None);
        assert_eq!(parse_age("age: x"), None);
        assert_eq!(parse_age("name: Asha"), None);
    }

    #[test]
    fn combinators() {
        assert_eq!(page_size_or_default(Some("50")), 50);
        assert_eq!(page_size_or_default(Some("0")), 20);
        assert_eq!(page_size_or_default(Some("ten")), 20);
        assert_eq!(page_size_or_default(None), 20);
    }

    #[test]
    fn first_and_count_works() {
        assert_eq!(first_and_count("age: 10\nx\nage: 20"), (Some(10), 2));
        assert_eq!(first_and_count("nothing here"), (None, 0));
    }
}
