// Day 042: fold & collect
// fold carries a running value through a list; collect builds any collection
// you name, including Result<Vec<_>, _> which stops at the first error.
use std::collections::{BTreeSet, HashMap};

/// Order total from (price, quantity) lines: fold keeps a running total.
pub fn total_cents(lines: &[(u32, u32)]) -> u32 {
    lines.iter().fold(0, |acc, (price, qty)| acc + price * qty)
}

/// The longest word, first one wins on a tie.
pub fn longest_word(text: &str) -> Option<&str> {
    text.split_whitespace().fold(None, |best, w| match best {
        Some(b) if b.len() >= w.len() => Some(b),
        _ => Some(w),
    })
}

/// Each word with its length.
pub fn word_lengths(text: &str) -> HashMap<String, usize> {
    text.split_whitespace()
        .map(|w| (w.to_lowercase(), w.len()))
        .collect()
}

/// First letter of each word, joined into one String.
pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().next())
        .collect()
}

/// Parses every entry, or returns the first one that fails.
pub fn parse_all(items: &[&str]) -> Result<Vec<i32>, String> {
    items
        .iter()
        .map(|s| {
            s.trim()
                .parse::<i32>()
                .map_err(|_| format!("not a number: {s:?}"))
        })
        .collect()
}

/// Exercise: (count, total, highest) in one pass.
pub fn summary(scores: &[u32]) -> (usize, u32, Option<u32>) {
    scores
        .iter()
        .fold((0, 0, None), |(count, total, high), &s| {
            let high = match high {
                Some(h) if h >= s => Some(h),
                _ => Some(s),
            };
            (count + 1, total + s, high)
        })
}

fn main() {
    println!("total: {}", total_cents(&[(120, 3), (450, 1), (899, 2)]));
    println!("longest: {:?}", longest_word("the quick brown fox"));
    println!("initials: {}", initials("Ada Byron Lovelace"));

    let unique: BTreeSet<char> = "mississippi".chars().collect();
    println!("unique letters: {unique:?}");

    println!("good: {:?}", parse_all(&["1", "2", "3"]));
    println!("bad: {:?}", parse_all(&["1", "x", "3"]));
    println!("summary: {:?}", summary(&[70, 95, 82]));

    let mut lengths: Vec<(String, usize)> = word_lengths("Rust is fun").into_iter().collect();
    lengths.sort();
    println!("lengths: {lengths:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_sums_and_finds_longest() {
        assert_eq!(total_cents(&[(100, 2), (50, 3)]), 350);
        assert_eq!(total_cents(&[]), 0);
        assert_eq!(longest_word("a bb ccc dd"), Some("ccc"));
        assert_eq!(longest_word("ab cd"), Some("ab"));
        assert_eq!(longest_word(""), None);
    }

    #[test]
    fn collect_into_map_and_string() {
        let m = word_lengths("Hello hello rust");
        assert_eq!(m.len(), 2);
        assert_eq!(m["rust"], 4);
        assert_eq!(initials("grace brewster hopper"), "gbh");
    }

    #[test]
    fn collect_results_stops_at_first_error() {
        assert_eq!(parse_all(&["4", " 5"]), Ok(vec![4, 5]));
        assert_eq!(
            parse_all(&["4", "five", "x"]),
            Err("not a number: \"five\"".to_string())
        );
    }

    #[test]
    fn summary_in_one_fold() {
        assert_eq!(summary(&[70, 95, 82]), (3, 247, Some(95)));
        assert_eq!(summary(&[]), (0, 0, None));
    }
}
