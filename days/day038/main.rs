// Day 038: Lifetimes in Structs
// A struct that holds a reference needs a lifetime parameter: the struct can't
// outlive the data it borrows. Zero-copy parsers use this to point into the
// original text instead of allocating new Strings.

/// One parsed log line, borrowing every field from the input text.
#[derive(Debug, PartialEq)]
pub struct LogEntry<'a> {
    pub time: &'a str,
    pub level: &'a str,
    pub message: &'a str,
}

impl<'a> LogEntry<'a> {
    /// "10:01 ERROR disk almost full" -> fields pointing into `line`.
    pub fn parse(line: &'a str) -> Option<LogEntry<'a>> {
        let mut parts = line.splitn(3, ' ');
        Some(LogEntry {
            time: parts.next()?,
            level: parts.next()?,
            message: parts.next()?.trim(),
        })
    }

    pub fn is_error(&self) -> bool {
        self.level == "ERROR"
    }
}

/// A cursor over a block of text: holds a borrowed &str and a position.
pub struct Tokens<'a> {
    rest: &'a str,
}

impl<'a> Tokens<'a> {
    pub fn new(text: &'a str) -> Self {
        Tokens { rest: text }
    }

    /// Next whitespace-separated token, borrowed from the original text.
    pub fn next_token(&mut self) -> Option<&'a str> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            return None;
        }
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (tok, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(tok)
    }
}

/// Exercise: parse a whole log and return only the error messages, still borrowed.
pub fn error_messages(log: &str) -> Vec<&str> {
    log.lines()
        .filter_map(LogEntry::parse)
        .filter(LogEntry::is_error)
        .map(|e| e.message)
        .collect()
}

fn main() {
    let log = String::from(
        "10:01 ERROR disk almost full\n10:02 INFO all good\nbroken\n10:03 ERROR file not found",
    );
    for line in log.lines() {
        println!("{:?}", LogEntry::parse(line));
    }
    println!("errors: {:?}", error_messages(&log));

    let mut t = Tokens::new("  hello   rust world ");
    while let Some(tok) = t.next_token() {
        println!("token {tok:?}");
    }
    // let entry;
    // {
    //     let line = String::from("10:00 INFO x y");
    //     entry = LogEntry::parse(&line);
    // } // error[E0597]: `line` does not live long enough
    // println!("{entry:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_entry() {
        let e = LogEntry::parse("10:01 ERROR disk full").unwrap();
        assert_eq!(
            e,
            LogEntry {
                time: "10:01",
                level: "ERROR",
                message: "disk full"
            }
        );
        assert!(e.is_error());
        assert_eq!(LogEntry::parse("broken"), None);
    }

    #[test]
    fn tokens() {
        let mut t = Tokens::new(" a  bb c");
        assert_eq!(t.next_token(), Some("a"));
        assert_eq!(t.next_token(), Some("bb"));
        assert_eq!(t.next_token(), Some("c"));
        assert_eq!(t.next_token(), None);
    }

    #[test]
    fn errors_only() {
        let log = "1 ERROR a\n2 INFO b\n3 ERROR c d";
        assert_eq!(error_messages(log), vec!["a", "c d"]);
    }
}
