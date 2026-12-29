// Day 012: Mutable Borrowing (&mut T)
// `&mut T` lends a value so the borrower can change it. While a mutable borrow
// exists, nothing else may read or write that value. That rule stops data races
// at compile time.

/// Add a tag to the list if it isn't there yet, keeping it sorted. Returns true if added.
pub fn add_tag(tags: &mut Vec<String>, tag: &str) -> bool {
    if tags.iter().any(|t| t == tag) {
        return false;
    }
    tags.push(tag.to_string());
    tags.sort();
    true
}

/// Change a number in place through a mutable reference.
pub fn bump(counter: &mut u64, by: u64) {
    *counter += by; // `*` dereferences: change the value the reference points at
}

/// Exercise: trim and lowercase every name in place, then remove duplicates.
pub fn normalise_all(names: &mut Vec<String>) {
    for n in names.iter_mut() {
        *n = n.trim().to_lowercase();
    }
    names.sort();
    names.dedup();
}

fn main() {
    let mut tags = vec!["rust".to_string(), "web".to_string()];
    add_tag(&mut tags, "cli");
    add_tag(&mut tags, "web"); // already there
    println!("tags {tags:?}");

    let mut visits = 0;
    bump(&mut visits, 3);
    bump(&mut visits, 2);
    println!("visits {visits}");

    let mut names = vec![" Asha ".to_string(), "asha".to_string(), "RAVI".to_string()];
    normalise_all(&mut names);
    println!("names {names:?}");

    // let r1 = &mut names;
    // let r2 = &mut names; // error[E0499]: cannot borrow `names` as mutable more than once
    // r1.push("x".into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_unique_sorted_tags() {
        let mut v = vec!["b".to_string(), "c".to_string()];
        assert!(add_tag(&mut v, "a"));
        assert!(!add_tag(&mut v, "c"));
        assert_eq!(v, vec!["a", "b", "c"]);
    }

    #[test]
    fn bumps_in_place() {
        let mut c = 1;
        bump(&mut c, 4);
        assert_eq!(c, 5);
    }

    #[test]
    fn normalises_in_place() {
        let mut n = vec![" Asha ".to_string(), "asha".into(), "RAVI".into()];
        normalise_all(&mut n);
        assert_eq!(n, vec!["asha", "ravi"]);
    }
}
