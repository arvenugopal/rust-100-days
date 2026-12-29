// Day 031: HashSet<T>
// A HashSet holds unique values with fast membership checks. Set operations
// (union, intersection, difference) answer "what changed" questions directly.

use std::collections::{BTreeSet, HashSet};

/// Who joined, who left, and how many stayed between two class lists?
pub fn diff_lists<'a>(
    before: &[&'a str],
    after: &[&'a str],
) -> (Vec<&'a str>, Vec<&'a str>, usize) {
    let old: HashSet<&str> = before.iter().copied().collect();
    let new: HashSet<&str> = after.iter().copied().collect();
    let mut joined: Vec<&str> = new.difference(&old).copied().collect();
    let mut left: Vec<&str> = old.difference(&new).copied().collect();
    joined.sort();
    left.sort();
    (joined, left, old.intersection(&new).count())
}

/// First repeated email in a list, if any. `insert` returns false when the value was already there.
pub fn first_duplicate<'a>(emails: &[&'a str]) -> Option<&'a str> {
    let mut seen = HashSet::new();
    emails.iter().copied().find(|e| !seen.insert(*e))
}

/// Exercise: numbers that appear in every list (intersection of all), sorted.
pub fn common(lists: &[Vec<u32>]) -> Vec<u32> {
    let mut iter = lists.iter();
    let Some(first) = iter.next() else {
        return Vec::new();
    };
    let mut acc: BTreeSet<u32> = first.iter().copied().collect();
    for list in iter {
        let these: BTreeSet<u32> = list.iter().copied().collect();
        acc = acc.intersection(&these).copied().collect();
    }
    acc.into_iter().collect()
}

fn main() {
    let before = ["Asha", "Ravi", "Meena"];
    let after = ["Ravi", "Meena", "Arun"];
    let (joined, left, stayed) = diff_lists(&before, &after);
    println!("joined {joined:?}, left {left:?}, stayed {stayed}");
    println!(
        "duplicate: {:?}",
        first_duplicate(&["a@x.com", "b@x.com", "a@x.com"])
    );
    println!(
        "common: {:?}",
        common(&[vec![1, 2, 3, 4], vec![4, 2, 9], vec![2, 4]])
    );
    let a: HashSet<u32> = [1, 2, 3].into();
    let b: HashSet<u32> = [3, 4].into();
    let mut u: Vec<_> = a.union(&b).collect();
    u.sort();
    println!("union {u:?}, a has 2: {}", a.contains(&2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diffs() {
        let (j, l, s) = diff_lists(&["x", "y"], &["y", "z"]);
        assert_eq!((j, l, s), (vec!["z"], vec!["x"], 1));
    }

    #[test]
    fn duplicates() {
        assert_eq!(first_duplicate(&["a", "b", "a", "b"]), Some("a"));
        assert_eq!(first_duplicate(&["a", "b"]), None);
    }

    #[test]
    fn common_values() {
        assert_eq!(common(&[vec![2, 1], vec![1, 2, 3]]), vec![1, 2]);
        assert_eq!(common(&[vec![1], vec![2]]), Vec::<u32>::new());
        assert!(common(&[]).is_empty());
    }
}
