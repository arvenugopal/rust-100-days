// Day 011: Borrowing (&T)
// A reference `&T` lets a function read a value without taking ownership.
// The caller keeps the value. Any number of shared references can exist at once.

/// Count lines that contain `level` (e.g. "ERROR"). Borrows the log; the caller keeps it.
pub fn count_level(log: &str, level: &str) -> usize {
    log.lines().filter(|line| line.contains(level)).count()
}

/// Borrow a whole list of names to find the longest one's length.
pub fn longest_name_len(names: &[String]) -> usize {
    let mut longest = 0;
    for name in names {
        // `name` is &String here: borrowing inside a borrow
        if name.len() > longest {
            longest = name.len();
        }
    }
    longest
}

/// Exercise: true if every name in the list starts with `prefix`.
pub fn all_start_with(names: &[String], prefix: &str) -> bool {
    for name in names {
        if !name.starts_with(prefix) {
            return false;
        }
    }
    true
}

fn main() {
    let log = String::from("INFO started\nERROR file not found\nWARN low disk\nERROR timeout");
    let errors = count_level(&log, "ERROR"); // lend it
    let warns = count_level(&log, "WARN"); // lend it again
    println!("{errors} errors, {warns} warnings");
    println!("log still owned here: {} bytes", log.len());

    let names = vec!["alice".to_string(), "alex".to_string(), "bob".to_string()];
    let r1 = &names;
    let r2 = &names; // many shared borrows at once is fine
    println!("{} and {} names", r1.len(), r2.len());
    println!("longest name: {}", longest_name_len(&names));
    println!("all al*: {}", all_start_with(&names, "al"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_levels_without_taking_ownership() {
        let log = String::from("ERROR a\nINFO b\nERROR c");
        assert_eq!(count_level(&log, "ERROR"), 2);
        assert_eq!(log.lines().count(), 3); // still ours to use
    }

    #[test]
    fn longest() {
        let names = vec!["bob".to_string(), "alexis".to_string()];
        assert_eq!(longest_name_len(&names), 6);
        assert_eq!(longest_name_len(&[]), 0);
    }

    #[test]
    fn prefixes() {
        let names = vec!["alice".to_string(), "alex".to_string()];
        assert!(all_start_with(&names, "al"));
        assert!(!all_start_with(&names, "bob"));
    }
}
