// Day 081: MCP JSON-RPC init
// The initialize handshake: agree a protocol version, share capabilities, then
// wait for notifications/initialized before serving normal requests.
use std::collections::BTreeMap;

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

pub fn ok(id: &Json, result: Json) -> String {
    obj(vec![
        ("jsonrpc", s("2.0")),
        ("id", id.clone()),
        ("result", result),
    ])
    .to_string()
}

pub fn err(id: &Json, code: i64, message: &str) -> String {
    let error = obj(vec![
        ("code", Json::Num(code as f64)),
        ("message", s(message)),
    ]);
    obj(vec![
        ("jsonrpc", s("2.0")),
        ("id", id.clone()),
        ("error", error),
    ])
    .to_string()
}

pub const SUPPORTED: [&str; 2] = ["2025-11-25", "2025-06-18"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    New,
    Initializing,
    Ready,
}

#[derive(Debug)]
pub struct Server {
    pub phase: Phase,
    pub version: Option<String>,
    pub client: Option<String>,
}

impl Default for Server {
    fn default() -> Self {
        Server {
            phase: Phase::New,
            version: None,
            client: None,
        }
    }
}

impl Server {
    /// One incoming line in, at most one reply line out.
    pub fn handle_line(&mut self, line: &str) -> Option<String> {
        let msg = match parse(line) {
            Ok(m) => m,
            Err(e) => return Some(err(&Json::Null, -32700, &format!("parse error: {e}"))),
        };
        let id = msg.get("id").cloned();
        let method = msg.get("method").and_then(Json::as_str).unwrap_or("");
        let Some(id) = id else {
            // a notification: act on it, never reply
            if method == "notifications/initialized" && self.phase == Phase::Initializing {
                self.phase = Phase::Ready;
            }
            return None;
        };
        if msg.get("jsonrpc").and_then(Json::as_str) != Some("2.0") {
            return Some(err(&id, -32600, "jsonrpc must be \"2.0\""));
        }
        Some(match method {
            "initialize" => self.initialize(&id, msg.get("params")),
            "ping" => ok(&id, obj(vec![])),
            _ if self.phase != Phase::Ready => err(&id, -32600, "server not initialized yet"),
            other => err(&id, -32601, &format!("method not found: {other}")),
        })
    }

    fn initialize(&mut self, id: &Json, params: Option<&Json>) -> String {
        if self.phase != Phase::New {
            return err(id, -32600, "already initialized"); // exercise
        }
        let Some(params) = params else {
            return err(id, -32602, "initialize needs params");
        };
        let asked = params
            .get("protocolVersion")
            .and_then(Json::as_str)
            .unwrap_or("");
        let version = if SUPPORTED.contains(&asked) {
            asked
        } else {
            SUPPORTED[0]
        };
        self.version = Some(version.to_string());
        self.client = params
            .get("clientInfo")
            .and_then(|c| c.get("name"))
            .and_then(Json::as_str)
            .map(String::from);
        self.phase = Phase::Initializing;
        ok(
            id,
            obj(vec![
                ("protocolVersion", s(version)),
                (
                    "capabilities",
                    obj(vec![(
                        "tools",
                        obj(vec![("listChanged", Json::Bool(false))]),
                    )]),
                ),
                (
                    "serverInfo",
                    obj(vec![("name", s("day081-demo")), ("version", s("0.1.0"))]),
                ),
                ("instructions", s("Small demo server with text tools.")),
            ]),
        )
    }
}

fn main() {
    let mut server = Server::default();
    let lines = [
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"demo-client","version":"1.0"}}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"initialize","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"weather"}"#,
        r#"{oops"#,
    ];
    for line in lines {
        println!("-> {line}");
        match server.handle_line(line) {
            Some(reply) => println!("<- {reply}"),
            None => println!("   (notification, no reply)"),
        }
    }
    println!(
        "phase {:?}, version {:?}, client {:?}",
        server.phase, server.version, server.client
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init(version: &str) -> String {
        format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"{version}","clientInfo":{{"name":"t"}}}}}}"#
        )
    }

    #[test]
    fn handshake_reaches_ready() {
        let mut srv = Server::default();
        let reply = parse(&srv.handle_line(&init("2025-11-25")).unwrap()).unwrap();
        let result = reply.get("result").unwrap();
        assert_eq!(
            result.get("protocolVersion").and_then(Json::as_str),
            Some("2025-11-25")
        );
        assert!(result
            .get("capabilities")
            .and_then(|c| c.get("tools"))
            .is_some());
        assert_eq!(srv.phase, Phase::Initializing);
        assert_eq!(
            srv.handle_line(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#),
            None
        );
        assert_eq!(srv.phase, Phase::Ready);
        assert_eq!(srv.client.as_deref(), Some("t"));
    }

    #[test]
    fn unknown_version_gets_server_latest() {
        let mut srv = Server::default();
        let reply = srv.handle_line(&init("1999-01-01")).unwrap();
        assert!(reply.contains(r#""protocolVersion":"2025-11-25""#));
    }

    #[test]
    fn requests_before_ready_are_refused_but_ping_works() {
        let mut srv = Server::default();
        assert!(srv
            .handle_line(r#"{"jsonrpc":"2.0","id":7,"method":"tools/list"}"#)
            .unwrap()
            .contains("not initialized"));
        assert_eq!(
            srv.handle_line(r#"{"jsonrpc":"2.0","id":8,"method":"ping"}"#)
                .unwrap(),
            r#"{"id":8,"jsonrpc":"2.0","result":{}}"#
        );
    }

    #[test]
    fn replies_echo_the_id_and_errors_use_codes() {
        let mut srv = Server::default();
        let r = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":"abc","method":"ping"}"#)
            .unwrap();
        assert!(r.contains(r#""id":"abc""#));
        assert!(srv.handle_line("not json").unwrap().contains("-32700"));
        assert!(srv
            .handle_line(r#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#)
            .unwrap()
            .contains("-32600"));
    }

    #[test]
    fn second_initialize_rejected() {
        let mut srv = Server::default();
        srv.handle_line(&init("2025-06-18"));
        assert!(srv
            .handle_line(&init("2025-06-18"))
            .unwrap()
            .contains("already initialized"));
        assert_eq!(srv.version.as_deref(), Some("2025-06-18"));
    }
}
