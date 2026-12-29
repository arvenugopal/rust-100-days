// Day 031: HashSet<T>
// A HashSet holds unique values with fast membership checks. Set operations
// (union, intersection, difference) answer "what changed" questions directly.

use std::collections::{BTreeSet, HashSet};

/// Which firewall rules were added, removed, or kept between two versions?
pub fn diff_rules<'a>(
    before: &[&'a str],
    after: &[&'a str],
) -> (Vec<&'a str>, Vec<&'a str>, usize) {
    let old: HashSet<&str> = before.iter().copied().collect();
    let new: HashSet<&str> = after.iter().copied().collect();
    let mut added: Vec<&str> = new.difference(&old).copied().collect();
    let mut removed: Vec<&str> = old.difference(&new).copied().collect();
    added.sort();
    removed.sort();
    (added, removed, old.intersection(&new).count())
}

/// First duplicate IP in a list, if any. `insert` returns false when the value was already there.
pub fn first_duplicate<'a>(ips: &[&'a str]) -> Option<&'a str> {
    let mut seen = HashSet::new();
    ips.iter().copied().find(|ip| !seen.insert(*ip))
}

/// Exercise: ports open on every host (intersection of all), sorted.
pub fn common_ports(hosts: &[Vec<u16>]) -> Vec<u16> {
    let mut iter = hosts.iter();
    let Some(first) = iter.next() else {
        return Vec::new();
    };
    let mut common: BTreeSet<u16> = first.iter().copied().collect();
    for ports in iter {
        let these: BTreeSet<u16> = ports.iter().copied().collect();
        common = common.intersection(&these).copied().collect();
    }
    common.into_iter().collect()
}

fn main() {
    let before = ["allow 22", "allow 443", "deny any"];
    let after = ["allow 443", "allow 8443", "deny any"];
    let (added, removed, kept) = diff_rules(&before, &after);
    println!("added {added:?}, removed {removed:?}, kept {kept}");
    println!(
        "duplicate: {:?}",
        first_duplicate(&["10.0.0.1", "10.0.0.2", "10.0.0.1"])
    );
    println!(
        "common ports: {:?}",
        common_ports(&[vec![22, 80, 443], vec![443, 22, 9100], vec![22, 443]])
    );
    let a: HashSet<u16> = [1, 2, 3].into();
    let b: HashSet<u16> = [3, 4].into();
    let mut u: Vec<_> = a.union(&b).collect();
    u.sort();
    println!("union {u:?}, a has 2: {}", a.contains(&2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diffs() {
        let (a, r, k) = diff_rules(&["x", "y"], &["y", "z"]);
        assert_eq!((a, r, k), (vec!["z"], vec!["x"], 1));
    }

    #[test]
    fn duplicates() {
        assert_eq!(first_duplicate(&["a", "b", "a", "b"]), Some("a"));
        assert_eq!(first_duplicate(&["a", "b"]), None);
    }

    #[test]
    fn common() {
        assert_eq!(
            common_ports(&[vec![22, 80], vec![80, 22, 443]]),
            vec![22, 80]
        );
        assert_eq!(common_ports(&[vec![1], vec![2]]), Vec::<u16>::new());
        assert!(common_ports(&[]).is_empty());
    }
}
