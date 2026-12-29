// Day 083: MCP tools/call
// Run the named tool and return content. A malformed request is a JSON-RPC
// error; a tool that fails returns a normal result with isError: true.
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
            name: "repeat".into(),
            description: "Repeat a text 1 to 5 times.".into(),
            input_schema: schema(
                vec![
                    ("text", "string", "Text"),
                    ("times", "integer", "How many times, 1 to 5"),
                ],
                &["text", "times"],
            ),
        },
        ToolDef {
            name: "to_upper".into(),
            description: "Uppercase a text.".into(),
            input_schema: schema(vec![("text", "string", "Text to change")], &["text"]),
        },
    ]
}

fn text_result(text: &str, is_error: bool) -> Json {
    obj(vec![
        (
            "content",
            Json::Arr(vec![obj(vec![("type", s("text")), ("text", s(text))])]),
        ),
        ("isError", Json::Bool(is_error)),
    ])
}

/// Runs a tool. Err here means the tool itself failed (bad input, a failed
/// lookup): the client sees it as a result with isError, so the model can react.
fn run_tool(name: &str, args: &BTreeMap<String, Json>) -> Result<Json, String> {
    let text = || {
        args.get("text")
            .and_then(Json::as_str)
            .ok_or("text must be a string".to_string())
    };
    let num = |k: &str| {
        args.get(k)
            .and_then(Json::as_f64)
            .ok_or(format!("{k} must be a number"))
    };
    match name {
        "echo" => Ok(text_result(text()?, false)),
        "word_count" => Ok(text_result(
            &text()?.split_whitespace().count().to_string(),
            false,
        )),
        "to_upper" => Ok(text_result(&text()?.to_uppercase(), false)),
        "add" => {
            let sum = num("a")? + num("b")?;
            let mut r = text_result(&Json::Num(sum).to_string(), false);
            if let Json::Obj(m) = &mut r {
                // structured output next to the text, for clients that read it
                m.insert(
                    "structuredContent".into(),
                    obj(vec![("sum", Json::Num(sum))]),
                );
            }
            Ok(r)
        }
        "repeat" => {
            // exercise: a bad value is a tool error, not a protocol error
            let times = num("times")?;
            if !(1.0..=5.0).contains(&times) || times.fract() != 0.0 {
                return Err(format!(
                    "times must be a whole number from 1 to 5, got {times}"
                ));
            }
            Ok(text_result(&vec![text()?; times as usize].join(" "), false))
        }
        _ => Err(format!("no runner for {name}")),
    }
}

pub fn call(tools: &[ToolDef], params: Option<&Json>) -> Result<Json, (i64, String)> {
    let params = params
        .and_then(Json::as_object)
        .ok_or((-32602, "params must be an object".to_string()))?;
    let name = params
        .get("name")
        .and_then(Json::as_str)
        .ok_or((-32602, "params.name is required".to_string()))?;
    if !tools.iter().any(|t| t.name == name) {
        return Err((-32602, format!("unknown tool: {name}")));
    }
    let empty = BTreeMap::new();
    let args = match params.get("arguments") {
        None => &empty,
        Some(Json::Obj(m)) => m,
        Some(_) => return Err((-32602, "arguments must be an object".to_string())),
    };
    Ok(run_tool(name, args).unwrap_or_else(|e| text_result(&e, true)))
}

pub fn handle_line(tools: &[ToolDef], line: &str) -> Option<String> {
    let msg = match parse(line) {
        Ok(m) => m,
        Err(e) => return Some(err(&Json::Null, -32700, &e)),
    };
    let id = msg.get("id").cloned()?;
    Some(match msg.get("method").and_then(Json::as_str) {
        Some("tools/call") => match call(tools, msg.get("params")) {
            Ok(result) => ok(&id, result),
            Err((code, message)) => err(&id, code, &message),
        },
        Some(other) => err(&id, -32601, &format!("method not found: {other}")),
        None => err(&id, -32600, "method is required"),
    })
}

fn main() {
    let tools = demo_tools();
    let calls = [
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"word_count","arguments":{"text":"one two three"}}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"add","arguments":{"a":2,"b":40}}}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"add","arguments":{"a":"two","b":40}}}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"delete_everything","arguments":{}}}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"arguments":{}}}"#,
        r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"repeat","arguments":{"text":"hi","times":3}}}"#,
    ];
    for c in calls {
        println!("{}", handle_line(&tools, c).unwrap());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result_of(line: &str) -> Json {
        let reply = parse(&handle_line(&demo_tools(), line).unwrap()).unwrap();
        reply
            .get("result")
            .cloned()
            .unwrap_or_else(|| reply.get("error").cloned().unwrap())
    }

    fn call_line(name: &str, args: &str) -> String {
        format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"{name}","arguments":{args}}}}}"#
        )
    }

    fn text(r: &Json) -> String {
        r.get("content").and_then(Json::as_array).unwrap()[0]
            .get("text")
            .and_then(Json::as_str)
            .unwrap()
            .to_string()
    }

    #[test]
    fn text_content_returned() {
        let r = result_of(&call_line("to_upper", r#"{"text":"mcp"}"#));
        assert_eq!(text(&r), "MCP");
        assert_eq!(r.get("isError"), Some(&Json::Bool(false)));
    }

    #[test]
    fn structured_content_for_add() {
        let r = result_of(&call_line("add", r#"{"a":1.5,"b":2}"#));
        assert_eq!(text(&r), "3.5");
        assert_eq!(
            r.get("structuredContent").and_then(|c| c.get("sum")),
            Some(&Json::Num(3.5))
        );
    }

    #[test]
    fn tool_failure_is_a_result_with_is_error() {
        let r = result_of(&call_line("word_count", r#"{"text":5}"#));
        assert_eq!(r.get("isError"), Some(&Json::Bool(true)));
        assert_eq!(text(&r), "text must be a string");
    }

    #[test]
    fn bad_requests_are_protocol_errors() {
        assert_eq!(
            result_of(&call_line("nope", "{}")).get("code"),
            Some(&Json::Num(-32602.0))
        );
        let no_name = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{}}"#;
        assert_eq!(result_of(no_name).get("code"), Some(&Json::Num(-32602.0)));
        assert_eq!(
            result_of(&call_line("echo", "[1]")).get("code"),
            Some(&Json::Num(-32602.0))
        );
    }

    #[test]
    fn repeat_range_is_a_tool_error() {
        assert_eq!(
            text(&result_of(&call_line(
                "repeat",
                r#"{"text":"a","times":2}"#
            ))),
            "a a"
        );
        let r = result_of(&call_line("repeat", r#"{"text":"a","times":9}"#));
        assert_eq!(r.get("isError"), Some(&Json::Bool(true)));
    }
}
