// Day 010: Move Semantics
// Assigning or passing a heap value (String, Vec) moves it: the old name becomes unusable.
// Simple stack values that implement Copy (integers, bool, char, f64) are copied instead.

/// Copy types: `a` is still usable after `b = a`.
pub fn copy_demo() -> (u32, u32) {
    let a: u32 = 1500;
    let b = a; // copy
    (a, b)
}

/// Moving a Vec into a function and getting results back out.
pub fn split_by_prefix(hosts: Vec<String>, prefix: &str) -> (Vec<String>, Vec<String>) {
    let mut matched = Vec::new();
    let mut rest = Vec::new();
    for h in hosts {
        // `for h in hosts` moves each String out of the Vec: no clones needed
        if h.starts_with(prefix) {
            matched.push(h);
        } else {
            rest.push(h);
        }
    }
    (matched, rest)
}

/// Exercise: move a String into a struct-like tuple and return it.
/// The caller's `owner` String moves into the tuple without copying its bytes.
pub fn tag(owner: String, id: u32) -> (u32, String) {
    (id, owner)
}

fn main() {
    let (a, b) = copy_demo();
    println!("copy: a={a} b={b}");

    let s1 = String::from("payload");
    let s2 = s1; // move: s1 is no longer valid
                 // println!("{s1}"); // error[E0382]: borrow of moved value: `s1`
    println!("moved: {s2}");

    let hosts = vec![
        "web-01".to_string(),
        "db-01".to_string(),
        "web-02".to_string(),
    ];
    let (web, other) = split_by_prefix(hosts, "web");
    println!("web: {web:?}, other: {other:?}");

    let t = tag(String::from("team-network"), 7);
    println!("tag {t:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_types_stay_usable() {
        assert_eq!(copy_demo(), (1500, 1500));
    }

    #[test]
    fn splits_without_cloning() {
        let hosts = vec!["web-01".into(), "db-01".into(), "web-02".into()];
        let (web, other) = split_by_prefix(hosts, "web");
        assert_eq!(web, vec!["web-01", "web-02"]);
        assert_eq!(other, vec!["db-01"]);
    }

    #[test]
    fn tags_owner() {
        assert_eq!(tag("x".into(), 1), (1, "x".to_string()));
    }
}
