// Day 037: Lifetimes Basics
// A lifetime is how long a reference stays valid. The compiler infers most of them.
// You write one when a function returns a reference and could have borrowed it
// from more than one input: `'a` ties the output to the inputs it came from.

/// The longer of two strings. The result lives as long as the shorter-lived input.
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

/// Only `config` is returned from, so only it needs the lifetime.
pub fn value_for<'c>(config: &'c str, key: &str) -> Option<&'c str> {
    config.lines().find_map(|line| {
        let (k, v) = line.split_once(':')?;
        if k.trim() == key {
            Some(v.trim())
        } else {
            None
        }
    })
}

/// Elision: one input reference, so the output borrows from it. No annotation needed.
pub fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or("")
}

/// Exercise: all log lines that mention `needle`, as slices of the original log (no copies).
pub fn matching_lines<'a>(log: &'a str, needle: &str) -> Vec<&'a str> {
    log.lines().filter(|l| l.contains(needle)).collect()
}

/// 'static: string literals live for the whole program.
pub fn severity_label(code: u8) -> &'static str {
    match code {
        0..=2 => "critical",
        3 => "error",
        4 => "warning",
        _ => "info",
    }
}

fn main() {
    let a = String::from("elephant");
    let result;
    {
        let b = String::from("cat");
        result = longer(&a, &b).to_string(); // copy out before `b` is dropped
                                             // let r = longer(&a, &b); // a reference here could not be used after this block
    }
    println!("longer: {result}");

    let cfg = String::from("name: Asha\ncity: Chennai");
    println!("{:?}", value_for(&cfg, "city"));
    println!("{}", first_line(&cfg));
    let log = "10:01 ERROR file missing\n10:02 INFO ok\n10:03 ERROR timeout";
    println!("{:?}", matching_lines(log, "ERROR"));
    println!("{}", severity_label(3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longer_picks_longest() {
        assert_eq!(longer("ab", "abc"), "abc");
        assert_eq!(longer("same", "size"), "same");
    }

    #[test]
    fn values_and_lines() {
        let cfg = "name: a\ncity: Madurai";
        assert_eq!(value_for(cfg, "city"), Some("Madurai"));
        assert_eq!(value_for(cfg, "age"), None);
        assert_eq!(first_line(""), "");
    }

    #[test]
    fn matches_borrow_the_log() {
        let log = String::from("x ERROR\ny\nz ERROR");
        let hits = matching_lines(&log, "ERROR");
        assert_eq!(hits, vec!["x ERROR", "z ERROR"]);
        assert_eq!(severity_label(1), "critical");
    }
}
