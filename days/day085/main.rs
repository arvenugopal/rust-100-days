// Day 085: MCP error codes
// Map every kind of bad message to its JSON-RPC code, never reply to a
// notification, and turn a panicking handler into -32603 instead of a crash.
use std::collections::BTreeMap;
use std::panic::{self, AssertUnwindSafe};

// ---- a small JSON value, parser and writer (std only; real code uses serde_json) ----
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(m) => m.get(key),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn as_array(&self) -> Option<&Vec<Json>> {
        match self {
            Json::Arr(v) => Some(v),
            _ => None,
        }
    }
    pub fn as_object(&self) -> Option<&BTreeMap<String, Json>> {
        match self {
            Json::Obj(m) => Some(m),
            _ => None,
        }
    }
}

pub fn s(text: &str) -> Json {
    Json::Str(text.to_string())
}

pub fn obj(fields: Vec<(&str, Json)>) -> Json {
    Json::Obj(
        fields
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    )
}

impl std::fmt::Display for Json {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        fn esc(t: &str) -> String {
            let mut o = String::from("\"");
            for c in t.chars() {
                match c {
                    '"' => o.push_str("\\\""),
                    '\\' => o.push_str("\\\\"),
                    '\n' => o.push_str("\\n"),
                    c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
                    c => o.push(c),
                }
            }
            o.push('"');
            o
        }
        match self {
            Json::Null => write!(f, "null"),
            Json::Bool(b) => write!(f, "{b}"),
            Json::Num(n) if n.fract() == 0.0 && n.abs() < 1e15 => write!(f, "{}", *n as i64),
            Json::Num(n) => write!(f, "{n}"),
            Json::Str(t) => write!(f, "{}", esc(t)),
            Json::Arr(v) => {
                let items: Vec<String> = v.iter().map(|x| x.to_string()).collect();
                write!(f, "[{}]", items.join(","))
            }
            Json::Obj(m) => {
                let items: Vec<String> = m.iter().map(|(k, v)| format!("{}:{v}", esc(k))).collect();
                write!(f, "{{{}}}", items.join(","))
            }
        }
    }
}

pub fn parse(text: &str) -> Result<Json, String> {
    struct P {
        c: Vec<char>,
        i: usize,
    }
    impl P {
        fn ws(&mut self) {
            while self.i < self.c.len() && self.c[self.i].is_whitespace() {
                self.i += 1;
            }
        }
        fn eat(&mut self, ch: char) -> Result<(), String> {
            self.ws();
            if self.c.get(self.i) == Some(&ch) {
                self.i += 1;
                Ok(())
            } else {
                Err(format!("expected '{ch}' at {}", self.i))
            }
        }
        fn value(&mut self) -> Result<Json, String> {
            self.ws();
            match self.c.get(self.i).copied() {
                Some('{') => {
                    self.i += 1;
                    let mut m = BTreeMap::new();
                    self.ws();
                    if self.c.get(self.i) == Some(&'}') {
                        self.i += 1;
                        return Ok(Json::Obj(m));
                    }
                    loop {
                        self.ws();
                        let k = self.string()?;
                        self.eat(':')?;
                        let v = self.value()?;
                        m.insert(k, v);
                        self.ws();
                        match self.c.get(self.i) {
                            Some(',') => self.i += 1,
                            Some('}') => {
                                self.i += 1;
                                return Ok(Json::Obj(m));
                            }
                            _ => return Err(format!("expected ',' or '}}' at {}", self.i)),
                        }
                    }
                }
                Some('[') => {
                    self.i += 1;
                    let mut v = Vec::new();
                    self.ws();
                    if self.c.get(self.i) == Some(&']') {
                        self.i += 1;
                        return Ok(Json::Arr(v));
                    }
                    loop {
                        v.push(self.value()?);
                        self.ws();
                        match self.c.get(self.i) {
                            Some(',') => self.i += 1,
                            Some(']') => {
                                self.i += 1;
                                return Ok(Json::Arr(v));
                            }
                            _ => return Err(format!("expected ',' or ']' at {}", self.i)),
                        }
                    }
                }
                Some('"') => Ok(Json::Str(self.string()?)),
                Some('t') => self.word("true", Json::Bool(true)),
                Some('f') => self.word("false", Json::Bool(false)),
                Some('n') => self.word("null", Json::Null),
                Some(c) if c == '-' || c.is_ascii_digit() => {
                    let start = self.i;
                    while self.i < self.c.len() && "+-.eE0123456789".contains(self.c[self.i]) {
                        self.i += 1;
                    }
                    let t: String = self.c[start..self.i].iter().collect();
                    t.parse()
                        .map(Json::Num)
                        .map_err(|_| format!("bad number {t:?}"))
                }
                _ => Err(format!("expected a value at {}", self.i)),
            }
        }
        fn word(&mut self, w: &str, v: Json) -> Result<Json, String> {
            let end = self.i + w.chars().count();
            if end <= self.c.len() && self.c[self.i..end].iter().collect::<String>() == w {
                self.i = end;
                Ok(v)
            } else {
                Err(format!("expected {w} at {}", self.i))
            }
        }
        fn string(&mut self) -> Result<String, String> {
            if self.c.get(self.i) != Some(&'"') {
                return Err(format!("expected a string at {}", self.i));
            }
            self.i += 1;
            let mut out = String::new();
            loop {
                let ch = *self.c.get(self.i).ok_or("unterminated string")?;
                self.i += 1;
                match ch {
                    '"' => return Ok(out),
                    '\\' => {
                        let e = *self.c.get(self.i).ok_or("unterminated escape")?;
                        self.i += 1;
                        match e {
                            'n' => out.push('\n'),
                            't' => out.push('\t'),
                            'r' => out.push('\r'),
                            'u' => {
                                let hex: String = self
                                    .c
                                    .get(self.i..self.i + 4)
                                    .ok_or("short \\u")?
                                    .iter()
                                    .collect();
                                let code =
                                    u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u escape")?;
                                out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                                self.i += 4;
                            }
                            other => out.push(other),
                        }
                    }
                    c => out.push(c),
                }
            }
        }
    }
    let mut p = P {
        c: text.chars().collect(),
        i: 0,
    };
    let v = p.value()?;
    p.ws();
    if p.i != p.c.len() {
        return Err(format!("unexpected text at {}", p.i));
    }
    Ok(v)
}
// ---- end of the JSON helper ----

pub const PARSE_ERROR: i64 = -32700;
pub const INVALID_REQUEST: i64 = -32600;
pub const METHOD_NOT_FOUND: i64 = -32601;
pub const INVALID_PARAMS: i64 = -32602;
pub const INTERNAL_ERROR: i64 = -32603;

pub fn err_reply(id: &Json, code: i64, message: &str, data: Option<Json>) -> String {
    let mut e = vec![("code", Json::Num(code as f64)), ("message", s(message))];
    if let Some(d) = data {
        e.push(("data", d));
    }
    obj(vec![
        ("jsonrpc", s("2.0")),
        ("id", id.clone()),
        ("error", obj(e)),
    ])
    .to_string()
}

pub const TOOLS: [&str; 3] = ["echo", "word_count", "explode"];

#[derive(Default)]
pub struct Server {
    pub errors: BTreeMap<i64, u32>,
}

impl Server {
    fn fail(&mut self, id: &Json, code: i64, message: &str, data: Option<Json>) -> Option<String> {
        *self.errors.entry(code).or_insert(0) += 1;
        Some(err_reply(id, code, message, data))
    }

    pub fn handle_line(&mut self, line: &str) -> Option<String> {
        let msg = match parse(line) {
            Ok(m) => m,
            Err(_) => return self.fail(&Json::Null, PARSE_ERROR, "parse error", None),
        };
        if msg.as_object().is_none() {
            return self.fail(
                &Json::Null,
                INVALID_REQUEST,
                "a request must be a JSON object",
                None,
            );
        }
        let id = msg.get("id").cloned();
        let method = msg.get("method").and_then(Json::as_str);
        let Some(id) = id else {
            return None; // notification: no reply, even if unknown or broken
        };
        if !matches!(id, Json::Str(_) | Json::Num(_)) {
            return self.fail(
                &Json::Null,
                INVALID_REQUEST,
                "id must be a string or a number",
                None,
            );
        }
        if msg.get("jsonrpc").and_then(Json::as_str) != Some("2.0") {
            return self.fail(&id, INVALID_REQUEST, "jsonrpc must be \"2.0\"", None);
        }
        let Some(method) = method else {
            return self.fail(&id, INVALID_REQUEST, "method is required", None);
        };
        match method {
            "ping" => Some(
                obj(vec![
                    ("jsonrpc", s("2.0")),
                    ("id", id),
                    ("result", obj(vec![])),
                ])
                .to_string(),
            ),
            "tools/call" => self.tools_call(&id, msg.get("params")),
            other => self.fail(
                &id,
                METHOD_NOT_FOUND,
                &format!("method not found: {other}"),
                None,
            ),
        }
    }

    fn tools_call(&mut self, id: &Json, params: Option<&Json>) -> Option<String> {
        let Some(p) = params.and_then(Json::as_object) else {
            return self.fail(id, INVALID_PARAMS, "params must be an object", None);
        };
        let name = p.get("name").and_then(Json::as_str).unwrap_or("");
        if !TOOLS.contains(&name) {
            // exercise: tell the caller what exists
            let available = obj(vec![(
                "available",
                Json::Arr(TOOLS.iter().map(|t| s(t)).collect()),
            )]);
            return self.fail(
                id,
                INVALID_PARAMS,
                &format!("unknown tool: {name:?}"),
                Some(available),
            );
        }
        let text = p
            .get("arguments")
            .and_then(|a| a.get("text"))
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string();
        let tool = name.to_string();
        // A panic inside the tool becomes an error reply, not a dead server.
        let outcome = panic::catch_unwind(AssertUnwindSafe(|| match tool.as_str() {
            "echo" => text.clone(),
            "word_count" => text.split_whitespace().count().to_string(),
            _ => panic!("explode tool always fails"),
        }));
        match outcome {
            Ok(out) => {
                let content = Json::Arr(vec![obj(vec![("type", s("text")), ("text", s(&out))])]);
                let result = obj(vec![("content", content), ("isError", Json::Bool(false))]);
                Some(
                    obj(vec![
                        ("jsonrpc", s("2.0")),
                        ("id", id.clone()),
                        ("result", result),
                    ])
                    .to_string(),
                )
            }
            Err(_) => self.fail(
                id,
                INTERNAL_ERROR,
                "internal error while running the tool",
                None,
            ),
        }
    }
}

fn main() {
    panic::set_hook(Box::new(|_| {})); // keep the demo output clean; real servers log to stderr
    let mut srv = Server::default();
    let lines = [
        "{not json",
        "[1, 2, 3]",
        r#"{"jsonrpc":"2.0","id":{"x":1},"method":"ping"}"#,
        r#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":2}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"resources/list"}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":"echo"}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"delete"}}"#,
        r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"explode"}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/whatever"}"#,
        r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"word_count","arguments":{"text":"still alive"}}}"#,
    ];
    for line in lines {
        match srv.handle_line(line) {
            Some(r) => println!("{r}"),
            None => println!("(no reply)"),
        }
    }
    let _ = panic::take_hook();
    println!("error counts: {:?}", srv.errors);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(reply: Option<String>) -> i64 {
        parse(&reply.unwrap())
            .unwrap()
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(Json::as_f64)
            .unwrap() as i64
    }

    #[test]
    fn parse_and_invalid_request() {
        let mut s = Server::default();
        let r = s.handle_line("{bad").unwrap();
        assert!(r.contains(r#""id":null"#));
        assert_eq!(code(Some(r)), PARSE_ERROR);
        assert_eq!(code(s.handle_line("42")), INVALID_REQUEST);
        assert_eq!(
            code(s.handle_line(r#"{"jsonrpc":"2.0","id":[1],"method":"ping"}"#)),
            INVALID_REQUEST
        );
        assert_eq!(
            code(s.handle_line(r#"{"id":1,"method":"ping"}"#)),
            INVALID_REQUEST
        );
        assert_eq!(
            code(s.handle_line(r#"{"jsonrpc":"2.0","id":1}"#)),
            INVALID_REQUEST
        );
    }

    #[test]
    fn method_and_params() {
        let mut s = Server::default();
        assert_eq!(
            code(s.handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"nope"}"#)),
            METHOD_NOT_FOUND
        );
        assert_eq!(
            code(s.handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"tools/call"}"#)),
            INVALID_PARAMS
        );
    }

    #[test]
    fn notifications_never_get_replies() {
        let mut s = Server::default();
        assert_eq!(
            s.handle_line(r#"{"jsonrpc":"2.0","method":"anything"}"#),
            None
        );
        assert_eq!(s.handle_line(r#"{"method":"no version either"}"#), None);
    }

    #[test]
    fn panic_becomes_internal_error_and_server_continues() {
        let mut s = Server::default();
        let r = s.handle_line(
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"explode"}}"#,
        );
        assert_eq!(code(r), INTERNAL_ERROR);
        let ok = s.handle_line(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"echo","arguments":{"text":"hi"}}}"#);
        assert!(ok.unwrap().contains(r#""text":"hi""#));
        assert_eq!(s.errors.get(&INTERNAL_ERROR), Some(&1));
    }

    #[test]
    fn unknown_tool_lists_available() {
        let mut s = Server::default();
        let r = s
            .handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"x"}}"#)
            .unwrap();
        assert!(r.contains(r#""data":{"available":["echo","word_count","explode"]}"#));
    }
}
