// Day 001c (bonus): Reading Compiler Errors
// A compiler error has a code, a summary, a location and labels. This program
// reads error text the way you should: piece by piece.

/// Split `error[E0382]: borrow of moved value` into ("E0382", "borrow of moved value").
pub fn parse_header(line: &str) -> Option<(String, String)> {
    let rest = line.trim().strip_prefix("error[")?;
    let (code, summary) = rest.split_once("]:")?;
    Some((code.to_string(), summary.trim().to_string()))
}

/// Exercise: read ` --> src/main.rs:5:20` into ("src/main.rs", 5, 20).
pub fn parse_location(line: &str) -> Option<(String, u32, u32)> {
    let rest = line.trim().strip_prefix("-->")?.trim();
    // rsplitn works from the right, so a path with a drive letter keeps its colon.
    let mut parts = rest.rsplitn(3, ':');
    let column = parts.next()?.parse().ok()?;
    let line_no = parts.next()?.parse().ok()?;
    let file = parts.next()?;
    Some((file.to_string(), line_no, column))
}

/// A beginner explanation for the error codes met most often.
pub fn explain(code: &str) -> &'static str {
    match code {
        "E0308" => "mismatched types: the value's type is not the one expected",
        "E0382" => "a value was used after it was moved to another owner",
        "E0384" => "a variable that is not `mut` was assigned twice",
        "E0425" => "this name does not exist here: check spelling and scope",
        "E0499" => "two mutable borrows of the same value at the same time",
        "E0502" => "a mutable borrow while a shared borrow is still in use",
        "E0106" => "a returned reference needs a lifetime",
        "E0277" => "a type is missing a trait that this code needs",
        _ => "not in the beginner list: run `rustc --explain` with this code",
    }
}

/// Is this line an error, a warning, or something else?
pub fn severity(line: &str) -> &'static str {
    let line = line.trim_start();
    if line.starts_with("error") {
        "error"
    } else if line.starts_with("warning") {
        "warning"
    } else {
        "other"
    }
}

fn main() {
    let report = "error[E0382]: borrow of moved value: `name`\n --> src/main.rs:5:20\nwarning: unused variable: `x`";

    for line in report.lines() {
        if let Some((code, summary)) = parse_header(line) {
            println!("code {code}: {summary}");
            println!("  in plain words: {}", explain(&code));
        } else if let Some((file, line_no, col)) = parse_location(line) {
            println!("  look at {file}, line {line_no}, column {col}");
        } else {
            println!("[{}] {}", severity(line), line.trim());
        }
    }

    // Uncomment one line at a time, compile, and read the error.
    // let n: i32 = "five";                        // E0308
    // let s = String::from("a"); let t = s; println!("{s}"); // E0382
    // let x = 1; x = 2;                           // E0384
    // println!("{undefined_name}");               // E0425
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_header() {
        let (code, summary) = parse_header("error[E0308]: mismatched types").unwrap();
        assert_eq!(code, "E0308");
        assert_eq!(summary, "mismatched types");
        assert!(parse_header("warning: unused").is_none());
    }

    #[test]
    fn reads_location() {
        assert_eq!(
            parse_location(" --> src/main.rs:5:20"),
            Some(("src/main.rs".to_string(), 5, 20))
        );
        assert_eq!(
            parse_location("--> C:\\app\\main.rs:12:3"),
            Some(("C:\\app\\main.rs".to_string(), 12, 3))
        );
        assert_eq!(parse_location("  |"), None);
        assert_eq!(parse_location("--> main.rs:x:1"), None);
    }

    #[test]
    fn explains_common_codes() {
        assert!(explain("E0382").contains("moved"));
        assert!(explain("E9999").contains("rustc --explain"));
    }

    #[test]
    fn sorts_severity() {
        assert_eq!(severity("error[E0425]: x"), "error");
        assert_eq!(severity("warning: y"), "warning");
        assert_eq!(severity(" = note: z"), "other");
    }
}
