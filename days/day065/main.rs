// Day 065: Structured logging
// Log events as key/value fields (logfmt or JSON lines), filter by level, and
// carry context like a request id on every line. Real projects use `tracing`.
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let s = match self {
            Level::Trace => "trace",
            Level::Debug => "debug",
            Level::Info => "info",
            Level::Warn => "warn",
            Level::Error => "error",
        };
        f.write_str(s)
    }
}

#[derive(Debug, Clone)]
pub struct Event {
    pub level: Level,
    pub msg: String,
    pub fields: Vec<(String, String)>,
}

const SECRET_KEYS: [&str; 3] = ["password", "token", "secret"];

fn logfmt_value(v: &str) -> String {
    if v.is_empty() || v.contains([' ', '"', '=']) {
        format!("\"{}\"", v.replace('"', "\\\""))
    } else {
        v.to_string()
    }
}

fn json_string(v: &str) -> String {
    format!(
        "\"{}\"",
        v.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
    )
}

impl Event {
    pub fn to_logfmt(&self) -> String {
        let mut out = format!("level={} msg={}", self.level, logfmt_value(&self.msg));
        for (k, v) in &self.fields {
            out.push_str(&format!(" {k}={}", logfmt_value(v)));
        }
        out
    }

    pub fn to_json(&self) -> String {
        let mut parts = vec![
            format!("\"level\":{}", json_string(&self.level.to_string())),
            format!("\"msg\":{}", json_string(&self.msg)),
        ];
        for (k, v) in &self.fields {
            parts.push(format!("{}:{}", json_string(k), json_string(v)));
        }
        format!("{{{}}}", parts.join(","))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Format {
    Logfmt,
    Json,
}

#[derive(Clone)]
pub struct Logger {
    min: Level,
    format: Format,
    context: Vec<(String, String)>,
    pub sink: Rc<RefCell<Vec<String>>>,
}

impl Logger {
    pub fn new(min: Level, format: Format) -> Self {
        Logger {
            min,
            format,
            context: Vec::new(),
            sink: Rc::new(RefCell::new(Vec::new())),
        }
    }

    /// A child logger that adds these fields to every event. Shares the sink.
    pub fn with_context(&self, fields: &[(&str, &str)]) -> Logger {
        let mut child = self.clone();
        child
            .context
            .extend(fields.iter().map(|(k, v)| (k.to_string(), v.to_string())));
        child
    }

    pub fn log(&self, level: Level, msg: &str, fields: &[(&str, &dyn fmt::Display)]) {
        if level < self.min {
            return; // filtered out before any formatting work
        }
        let mut all = self.context.clone();
        for (k, v) in fields {
            // exercise: secrets are redacted here, so callers can't forget
            let value = if SECRET_KEYS.contains(k) {
                "***".to_string()
            } else {
                v.to_string()
            };
            all.push((k.to_string(), value));
        }
        let event = Event {
            level,
            msg: msg.to_string(),
            fields: all,
        };
        let line = match self.format {
            Format::Logfmt => event.to_logfmt(),
            Format::Json => event.to_json(),
        };
        self.sink.borrow_mut().push(line);
    }

    pub fn info(&self, msg: &str, fields: &[(&str, &dyn fmt::Display)]) {
        self.log(Level::Info, msg, fields);
    }
    pub fn debug(&self, msg: &str, fields: &[(&str, &dyn fmt::Display)]) {
        self.log(Level::Debug, msg, fields);
    }
    pub fn warn(&self, msg: &str, fields: &[(&str, &dyn fmt::Display)]) {
        self.log(Level::Warn, msg, fields);
    }
}

fn handle_purchase(log: &Logger, request_id: &str, user_id: u32, items: u32) {
    let log = log.with_context(&[("request_id", request_id)]);
    log.debug("loading cart", &[("user_id", &user_id)]);
    log.info("purchase", &[("user_id", &user_id), ("items", &items)]);
    if items > 10 {
        log.warn("large order", &[("items", &items)]);
    }
}

fn main() {
    let log = Logger::new(Level::Info, Format::Logfmt);
    handle_purchase(&log, "req-1", 7, 3);
    handle_purchase(&log, "req-2", 9, 12);
    log.info("login", &[("user", &"asha"), ("password", &"hunter2")]);
    for line in log.sink.borrow().iter() {
        println!("{line}");
    }

    let json = Logger::new(Level::Debug, Format::Json);
    handle_purchase(&json, "req-3", 1, 1);
    for line in json.sink.borrow().iter() {
        println!("{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_are_ordered_and_filtered() {
        assert!(Level::Error > Level::Warn && Level::Debug < Level::Info);
        let log = Logger::new(Level::Warn, Format::Logfmt);
        log.info("hidden", &[]);
        log.warn("shown", &[]);
        assert_eq!(*log.sink.borrow(), vec!["level=warn msg=shown"]);
    }

    #[test]
    fn logfmt_quotes_when_needed() {
        let log = Logger::new(Level::Info, Format::Logfmt);
        log.info("user signed up", &[("name", &"Asha Rao"), ("age", &31)]);
        assert_eq!(
            log.sink.borrow()[0],
            r#"level=info msg="user signed up" name="Asha Rao" age=31"#
        );
    }

    #[test]
    fn json_lines_escape() {
        let log = Logger::new(Level::Info, Format::Json);
        log.info("say \"hi\"", &[("n", &2)]);
        assert_eq!(
            log.sink.borrow()[0],
            r#"{"level":"info","msg":"say \"hi\"","n":"2"}"#
        );
    }

    #[test]
    fn context_is_on_every_line() {
        let log = Logger::new(Level::Debug, Format::Logfmt);
        handle_purchase(&log, "abc", 5, 11);
        let lines = log.sink.borrow();
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|l| l.contains("request_id=abc")));
    }

    #[test]
    fn secrets_are_redacted() {
        for format in [Format::Logfmt, Format::Json] {
            let log = Logger::new(Level::Info, format);
            log.info("login", &[("password", &"hunter2"), ("token", &"t-123")]);
            let line = &log.sink.borrow()[0];
            assert!(!line.contains("hunter2") && !line.contains("t-123"));
            assert!(line.contains("***"));
        }
    }
}
