// Day 030: HashMap<K, V>
// A HashMap stores values by key with fast lookup. Keys must implement Eq + Hash.
// The entry API inserts or updates in one step. Iteration order is not defined;
// use BTreeMap when you need keys sorted.

use std::collections::HashMap;

/// Count how often each word appears.
pub fn word_count(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for w in text.split_whitespace() {
        *counts.entry(w.to_lowercase()).or_insert(0) += 1;
    }
    counts
}

/// Group names by their first letter: "Asha" goes under 'a'.
pub fn group_by_letter<'a>(names: &[&'a str]) -> HashMap<char, Vec<&'a str>> {
    let mut groups: HashMap<char, Vec<&str>> = HashMap::new();
    for n in names {
        if let Some(c) = n.chars().next() {
            groups.entry(c.to_ascii_lowercase()).or_default().push(n);
        }
    }
    groups
}

/// Exercise: build a phone book from "name number" lines. A later line for the same
/// name replaces the earlier number. Return the names whose number changed.
pub fn phone_book(lines: &[&str]) -> (HashMap<String, String>, Vec<String>) {
    let mut book = HashMap::new();
    let mut changed = Vec::new();
    for line in lines {
        let mut parts = line.split_whitespace();
        let (Some(name), Some(number)) = (parts.next(), parts.next()) else {
            continue;
        };
        match book.insert(name.to_string(), number.to_string()) {
            Some(old) if old != number => changed.push(name.to_string()),
            _ => {}
        }
    }
    (book, changed)
}

fn main() {
    let counts = word_count("the cat sat on the mat The end");
    println!(
        "'the' appears {} times",
        counts.get("the").copied().unwrap_or(0)
    );
    println!("has 'dog': {}", counts.contains_key("dog"));

    let groups = group_by_letter(&["Asha", "Ravi", "Arun", "Meena"]);
    let mut letters: Vec<_> = groups.keys().collect();
    letters.sort();
    for c in letters {
        println!("{c}: {:?}", groups[c]);
    }

    let (book, changed) = phone_book(&["Asha 98400", "Ravi 98411", "Asha 90000"]);
    println!("{} entries, changed: {changed:?}", book.len());

    let mut prices: HashMap<&str, u32> = HashMap::from([("tea", 20), ("coffee", 35)]);
    prices.remove("tea");
    for (item, price) in &prices {
        println!("{item} -> {price}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let c = word_count("a b A c");
        assert_eq!(c["a"], 2);
        assert_eq!(c.get("z"), None);
    }

    #[test]
    fn groups() {
        let g = group_by_letter(&["Asha", "Ravi", "arun", ""]);
        assert_eq!(g[&'a'], vec!["Asha", "arun"]);
        assert_eq!(g.len(), 2);
    }

    #[test]
    fn phone_changes() {
        let (b, changed) = phone_book(&["a 1", "b 2", "a 1", "a 3", "bad"]);
        assert_eq!(b["a"], "3");
        assert_eq!(changed, vec!["a"]); // "a 1" twice is not a change
    }
}
