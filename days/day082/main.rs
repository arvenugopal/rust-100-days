// Day 082: MCP tools/list
// Clients discover tools with tools/list: name, description and inputSchema.
// Long lists come in pages linked by an opaque nextCursor.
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

fn schema(props: Vec<(&str, &str, &str)>, required: &[&str]) -> Json {
    let properties = props
        .into_iter()
        .map(|(name, ty, desc)| (name, obj(vec![("type", s(ty)), ("description", s(desc))])))
        .collect();
    obj(vec![
        ("type", s("object")),
        ("properties", obj(properties)),
        (
            "required",
            Json::Arr(required.iter().map(|r| s(r)).collect()),
        ),
    ])
}

#[derive(Debug, Clone)]
pub struct ToolDef {
    pub name: String,
    pub description: String,
    pub input_schema: Json,
}

impl ToolDef {
    pub fn to_json(&self) -> Json {
        obj(vec![
            ("name", s(&self.name)),
            ("description", s(&self.description)),
            ("inputSchema", self.input_schema.clone()),
        ])
    }
}

pub fn demo_tools() -> Vec<ToolDef> {
    vec![
        ToolDef {
            name: "echo".into(),
            description: "Return the text unchanged.".into(),
            input_schema: schema(vec![("text", "string", "Text to send back")], &["text"]),
        },
        ToolDef {
            name: "word_count".into(),
            description: "Count the words in a text.".into(),
            input_schema: schema(vec![("text", "string", "Text to count")], &["text"]),
        },
        ToolDef {
            name: "add".into(),
            description: "Add two numbers.".into(),
            input_schema: schema(
                vec![
                    ("a", "number", "First number"),
                    ("b", "number", "Second number"),
                ],
                &["a", "b"],
            ),
        },
        ToolDef {
            name: "to_upper".into(),
            description: "Uppercase a text.".into(),
            input_schema: schema(vec![("text", "string", "Text to change")], &["text"]),
        },
    ]
}

pub struct Server {
    pub tools: Vec<ToolDef>,
    pub page_size: usize,
    pub outbox: Vec<String>, // notifications waiting to be sent
}

impl Server {
    pub fn new(page_size: usize) -> Self {
        Server {
            tools: demo_tools(),
            page_size: page_size.max(1),
            outbox: Vec::new(),
        }
    }

    pub fn list(&self, cursor: Option<&str>) -> Result<Json, String> {
        let start = match cursor {
            None => 0,
            Some(c) => c
                .parse::<usize>()
                .ok()
                .filter(|&i| i < self.tools.len())
                .ok_or(format!("invalid cursor {c:?}"))?,
        };
        let end = (start + self.page_size).min(self.tools.len());
        let page: Vec<Json> = self.tools[start..end]
            .iter()
            .map(ToolDef::to_json)
            .collect();
        let mut fields = vec![("tools", Json::Arr(page))];
        if end < self.tools.len() {
            fields.push(("nextCursor", s(&end.to_string())));
        }
        Ok(obj(fields))
    }

    pub fn handle_line(&mut self, line: &str) -> Option<String> {
        let msg = match parse(line) {
            Ok(m) => m,
            Err(e) => return Some(err(&Json::Null, -32700, &e)),
        };
        let id = msg.get("id").cloned()?; // notifications get no reply
        let method = msg.get("method").and_then(Json::as_str).unwrap_or("");
        Some(match method {
            "tools/list" => {
                let cursor = msg
                    .get("params")
                    .and_then(|p| p.get("cursor"))
                    .and_then(Json::as_str);
                match self.list(cursor) {
                    Ok(result) => ok(&id, result),
                    Err(e) => err(&id, -32602, &e),
                }
            }
            other => err(&id, -32601, &format!("method not found: {other}")),
        })
    }

    fn changed(&mut self) {
        self.outbox.push(
            obj(vec![
                ("jsonrpc", s("2.0")),
                ("method", s("notifications/tools/list_changed")),
            ])
            .to_string(),
        );
    }

    pub fn add_tool(&mut self, tool: ToolDef) {
        self.tools.push(tool);
        self.changed();
    }

    /// Exercise.
    pub fn remove_tool(&mut self, name: &str) -> bool {
        let before = self.tools.len();
        self.tools.retain(|t| t.name != name);
        let removed = self.tools.len() < before;
        if removed {
            self.changed();
        }
        removed
    }
}

fn main() {
    let mut srv = Server::new(3);
    let first = srv
        .handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#)
        .unwrap();
    println!("page 1: {first}");
    let cursor = parse(&first)
        .unwrap()
        .get("result")
        .and_then(|r| r.get("nextCursor"))
        .and_then(Json::as_str)
        .map(String::from);
    if let Some(c) = cursor {
        let line = format!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{{"cursor":"{c}"}}}}"#
        );
        println!("page 2: {}", srv.handle_line(&line).unwrap());
    }
    println!(
        "{}",
        srv.handle_line(
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/list","params":{"cursor":"99"}}"#
        )
        .unwrap()
    );

    srv.add_tool(ToolDef {
        name: "reverse".into(),
        description: "Reverse a text.".into(),
        input_schema: obj(vec![("type", s("object"))]),
    });
    println!("outbox: {:?}", srv.outbox);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(result: &Json) -> Vec<String> {
        result
            .get("tools")
            .and_then(Json::as_array)
            .unwrap()
            .iter()
            .map(|t| t.get("name").and_then(Json::as_str).unwrap().to_string())
            .collect()
    }

    #[test]
    fn single_page_has_no_cursor() {
        let r = Server::new(10).list(None).unwrap();
        assert_eq!(names(&r), vec!["echo", "word_count", "add", "to_upper"]);
        assert!(r.get("nextCursor").is_none());
    }

    #[test]
    fn paging_walks_every_tool_once() {
        let srv = Server::new(3);
        let p1 = srv.list(None).unwrap();
        let c = p1.get("nextCursor").and_then(Json::as_str).unwrap();
        let p2 = srv.list(Some(c)).unwrap();
        let mut all = names(&p1);
        all.extend(names(&p2));
        assert_eq!(all.len(), 4);
        assert!(p2.get("nextCursor").is_none());
    }

    #[test]
    fn schema_is_included() {
        let r = Server::new(10).list(None).unwrap();
        let add = &r.get("tools").and_then(Json::as_array).unwrap()[2];
        let schema = add.get("inputSchema").unwrap();
        assert_eq!(schema.get("required").unwrap().to_string(), r#"["a","b"]"#);
    }

    #[test]
    fn bad_cursor_is_invalid_params() {
        let mut srv = Server::new(2);
        let r = srv
            .handle_line(
                r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"cursor":"x"}}"#,
            )
            .unwrap();
        assert!(r.contains("-32602") && r.contains("invalid cursor"));
    }

    #[test]
    fn changes_queue_a_notification() {
        let mut srv = Server::new(10);
        assert!(srv.remove_tool("echo"));
        assert!(!srv.remove_tool("echo"));
        assert_eq!(srv.outbox.len(), 1);
        assert!(srv.outbox[0].contains("notifications/tools/list_changed"));
        assert!(!names(&srv.list(None).unwrap()).contains(&"echo".to_string()));
    }
}
