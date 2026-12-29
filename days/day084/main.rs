// Day 084: MCP schema validation
// Check every tools/call against the tool's published inputSchema and return
// all problems as a tool error, so the model can fix its arguments.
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

pub fn type_ok(value: &Json, ty: &str) -> bool {
    match (ty, value) {
        ("string", Json::Str(_))
        | ("boolean", Json::Bool(_))
        | ("array", Json::Arr(_))
        | ("object", Json::Obj(_)) => true,
        ("number", Json::Num(_)) => true,
        ("integer", Json::Num(n)) => n.fract() == 0.0,
        ("null", Json::Null) => true,
        _ => false,
    }
}

pub fn validate(schema: &Json, args: &Json) -> Vec<String> {
    let mut problems = Vec::new();
    let Some(given) = args.as_object() else {
        return vec!["arguments must be an object".into()];
    };
    let empty = BTreeMap::new();
    let props = schema
        .get("properties")
        .and_then(Json::as_object)
        .unwrap_or(&empty);

    if let Some(required) = schema.get("required").and_then(Json::as_array) {
        for r in required.iter().filter_map(Json::as_str) {
            if !given.contains_key(r) {
                problems.push(format!("{r}: required"));
            }
        }
    }
    for (name, value) in given {
        let Some(rule) = props.get(name) else {
            if schema.get("additionalProperties") == Some(&Json::Bool(false)) {
                problems.push(format!("{name}: not allowed"));
            }
            continue;
        };
        let wrong_type = rule
            .get("type")
            .and_then(Json::as_str)
            .filter(|ty| !type_ok(value, ty));
        if let Some(ty) = wrong_type {
            problems.push(format!("{name}: expected {ty}, got {value}"));
            continue;
        }
        let not_listed = rule
            .get("enum")
            .and_then(Json::as_array)
            .filter(|o| !o.contains(value));
        if let Some(options) = not_listed {
            let list: Vec<String> = options.iter().map(|o| o.to_string()).collect();
            problems.push(format!("{name}: must be one of {}", list.join(", ")));
        }
        if let Some(n) = value.as_f64() {
            if let Some(min) = rule
                .get("minimum")
                .and_then(Json::as_f64)
                .filter(|m| n < *m)
            {
                problems.push(format!("{name}: must be at least {min}"));
            }
            if let Some(max) = rule
                .get("maximum")
                .and_then(Json::as_f64)
                .filter(|m| n > *m)
            {
                problems.push(format!("{name}: must be at most {max}"));
            }
        }
        if let Some(text) = value.as_str() {
            // exercise: lengths in characters
            let len = text.chars().count() as f64;
            if let Some(min) = rule
                .get("minLength")
                .and_then(Json::as_f64)
                .filter(|m| len < *m)
            {
                problems.push(format!("{name}: must be at least {min} characters"));
            }
            if let Some(max) = rule
                .get("maxLength")
                .and_then(Json::as_f64)
                .filter(|m| len > *m)
            {
                problems.push(format!("{name}: must be at most {max} characters"));
            }
        }
    }
    problems
}

pub fn discount_schema() -> Json {
    parse(
        r#"{
        "type": "object",
        "properties": {
            "price": {"type": "number", "minimum": 0},
            "percent": {"type": "integer", "minimum": 1, "maximum": 90},
            "customer": {"type": "string", "enum": ["regular", "member", "staff"]},
            "code": {"type": "string", "maxLength": 20}
        },
        "required": ["price", "percent"],
        "additionalProperties": false
    }"#,
    )
    .expect("schema is fixed text")
}

/// Validates, then runs. Problems come back as a tool error.
pub fn call(args: &Json) -> Json {
    let problems = validate(&discount_schema(), args);
    let (text, is_error) = if problems.is_empty() {
        let price = args.get("price").and_then(Json::as_f64).unwrap_or(0.0);
        let pct = args.get("percent").and_then(Json::as_f64).unwrap_or(0.0);
        (format!("{:.2}", price * (100.0 - pct) / 100.0), false)
    } else {
        (format!("invalid arguments: {}", problems.join("; ")), true)
    };
    obj(vec![
        (
            "content",
            Json::Arr(vec![obj(vec![("type", s("text")), ("text", s(&text))])]),
        ),
        ("isError", Json::Bool(is_error)),
    ])
}

fn main() {
    for args in [
        r#"{"price": 499, "percent": 10, "customer": "member"}"#,
        r#"{"price": -5, "percent": 95, "customer": "vip", "colour": "red"}"#,
        r#"{"percent": 12.5}"#,
        r#"{"price": 100, "percent": 5, "code": "THIS-CODE-IS-FAR-TOO-LONG"}"#,
        r#"[1, 2]"#,
    ] {
        println!("{args}\n  -> {}", call(&parse(args).unwrap()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(args: &str) -> Vec<String> {
        validate(&discount_schema(), &parse(args).unwrap())
    }

    #[test]
    fn valid_call_runs() {
        assert!(check(r#"{"price": 200, "percent": 25}"#).is_empty());
        let r = call(&parse(r#"{"price": 200, "percent": 25}"#).unwrap());
        assert!(r.to_string().contains(r#""text":"150.00""#));
        assert_eq!(r.get("isError"), Some(&Json::Bool(false)));
    }

    #[test]
    fn every_problem_reported() {
        let p = check(r#"{"price": -1, "percent": 0, "customer": "vip", "x": 1}"#);
        assert_eq!(p.len(), 4, "{p:?}");
        assert!(p.contains(&"x: not allowed".to_string()));
        assert!(p.iter().any(|m| m.starts_with("customer: must be one of")));
    }

    #[test]
    fn types_and_required() {
        assert_eq!(
            check(r#"{"percent": 12.5}"#),
            vec!["price: required", "percent: expected integer, got 12.5"]
        );
        assert_eq!(
            check(r#"{"price": "100", "percent": 5}"#),
            vec!["price: expected number, got \"100\""]
        );
        assert_eq!(check("[]"), vec!["arguments must be an object"]);
    }

    #[test]
    fn invalid_args_are_tool_errors() {
        let r = call(&parse(r#"{"price": 1}"#).unwrap());
        assert_eq!(r.get("isError"), Some(&Json::Bool(true)));
    }

    #[test]
    fn string_length_in_characters() {
        assert!(check(r#"{"price": 1, "percent": 5, "code": "தமிழ்"}"#).is_empty());
        assert_eq!(
            check(r#"{"price": 1, "percent": 5, "code": "ABCDEFGHIJKLMNOPQRSTUVWXYZ"}"#),
            vec!["code: must be at most 20 characters"]
        );
    }
}
