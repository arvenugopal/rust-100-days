// Day 009: Ownership Basics
// Each value has one owner. When the owner goes out of scope, the value is dropped
// (its memory freed). Passing a String to a function moves ownership into it.

/// Takes ownership of `log` and returns the number of lines. `log` is dropped at the end.
pub fn consume_and_count(log: String) -> usize {
    log.lines().count()
}

/// Takes ownership, changes the value, and hands ownership back to the caller.
pub fn append_suffix(mut name: String, suffix: &str) -> String {
    name.push_str(suffix);
    name
}

/// Exercise: build a config line and give the caller ownership of it.
pub fn make_config_line(key: &str, value: &str) -> String {
    let line = format!("{key}={value}"); // `line` owns a new heap String
    line // ownership moves out to the caller; nothing is freed here
}

/// Shows a drop happening at the end of an inner scope; returns the order of events.
pub fn scope_demo() -> Vec<String> {
    let mut events = Vec::new();
    {
        let temp = String::from("temp buffer");
        events.push(format!("created {temp}"));
    } // `temp` dropped here
    events.push("temp is gone".to_string());
    events
}

fn main() {
    let log = String::from("line one\nline two\nline three");
    let n = consume_and_count(log);
    // println!("{log}"); // error[E0382]: borrow of moved value: `log`
    println!("{n} lines");

    let name = String::from("report");
    let name = append_suffix(name, "_final"); // moved in, moved back out
    println!("{name}");

    let copy = name.clone(); // explicit deep copy: two owners of two Strings
    println!("{name} and {copy}");

    println!("{}", make_config_line("theme", "dark"));
    for e in scope_demo() {
        println!("{e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_owned_log() {
        assert_eq!(consume_and_count("a\nb\nc".to_string()), 3);
    }

    #[test]
    fn ownership_round_trip() {
        assert_eq!(append_suffix("report".into(), "_final"), "report_final");
    }

    #[test]
    fn config_line() {
        assert_eq!(make_config_line("theme", "dark"), "theme=dark");
    }

    #[test]
    fn drop_order() {
        assert_eq!(scope_demo(), vec!["created temp buffer", "temp is gone"]);
    }
}
