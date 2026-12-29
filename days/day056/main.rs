// Day 056: JSON parsing basics
// A small recursive-descent JSON parser: one function per kind of value. Real
// projects use serde_json, but this shows what it does underneath.
use std::collections::BTreeMap;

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
    pub fn index(&self, i: usize) -> Option<&Json> {
        match self {
            Json::Arr(v) => v.get(i),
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
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(v) => Some(v),
            _ => None,
        }
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn err<T>(&self, what: &str) -> Result<T, String> {
        Err(format!("expected {what} at position {}", self.pos))
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn expect(&mut self, b: u8) -> Result<(), String> {
        if self.peek() == Some(b) {
            self.pos += 1;
            Ok(())
        } else {
            self.err(&format!("'{}'", b as char))
        }
    }

    fn value(&mut self) -> Result<Json, String> {
        match self.peek() {
            Some(b'{') => self.object(),
            Some(b'[') => self.array(),
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') => self.literal("true", Json::Bool(true)),
            Some(b'f') => self.literal("false", Json::Bool(false)),
            Some(b'n') => self.literal("null", Json::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => self.err("a value"),
        }
    }

    fn literal(&mut self, word: &str, v: Json) -> Result<Json, String> {
        if self.bytes[self.pos..].starts_with(word.as_bytes()) {
            self.pos += word.len();
            Ok(v)
        } else {
            self.err(word)
        }
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.pos;
        while self.pos < self.bytes.len()
            && matches!(
                self.bytes[self.pos],
                b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'
            )
        {
            self.pos += 1;
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos]).unwrap();
        text.parse()
            .map(Json::Num)
            .or_else(|_| self.err("a number"))
    }

    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            let rest = std::str::from_utf8(&self.bytes[self.pos..]).map_err(|e| e.to_string())?;
            let mut chars = rest.chars();
            let c = match chars.next() {
                Some(c) => c,
                None => return self.err("closing quote"),
            };
            self.pos += c.len_utf8();
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let esc = self.bytes.get(self.pos).copied();
                    self.pos += 1;
                    match esc {
                        Some(b'"') => out.push('"'),
                        Some(b'\\') => out.push('\\'),
                        Some(b'/') => out.push('/'),
                        Some(b'n') => out.push('\n'),
                        Some(b't') => out.push('\t'),
                        Some(b'r') => out.push('\r'),
                        Some(b'u') => {
                            let hex = self
                                .bytes
                                .get(self.pos..self.pos + 4)
                                .ok_or("short \\u escape")?;
                            let code =
                                u32::from_str_radix(std::str::from_utf8(hex).unwrap_or(""), 16)
                                    .map_err(|_| "bad \\u escape".to_string())?;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                            self.pos += 4;
                        }
                        _ => return self.err("a valid escape"),
                    }
                }
                c => out.push(c),
            }
        }
    }

    fn array(&mut self) -> Result<Json, String> {
        self.expect(b'[')?;
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.value()?);
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Json::Arr(items));
                }
                _ => return self.err("',' or ']'"),
            }
        }
    }

    fn object(&mut self) -> Result<Json, String> {
        self.expect(b'{')?;
        let mut map = BTreeMap::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Json::Obj(map));
        }
        loop {
            if self.peek() != Some(b'"') {
                return self.err("a string key");
            }
            let key = self.string()?;
            self.expect(b':')?;
            map.insert(key, self.value()?);
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Obj(map));
                }
                _ => return self.err("',' or '}'"),
            }
        }
    }
}

pub fn parse(text: &str) -> Result<Json, String> {
    let mut p = Parser {
        bytes: text.as_bytes(),
        pos: 0,
    };
    let v = p.value()?;
    if p.peek().is_some() {
        return p.err("end of input");
    }
    Ok(v)
}

/// Exercise: names of people aged 18 or over.
pub fn adult_names(text: &str) -> Result<Vec<String>, String> {
    let people = parse(text)?;
    let list = people.as_array().ok_or("expected a list of people")?;
    Ok(list
        .iter()
        .filter(|p| p.get("age").and_then(Json::as_f64).unwrap_or(0.0) >= 18.0)
        .filter_map(|p| p.get("name").and_then(Json::as_str).map(String::from))
        .collect())
}

fn main() {
    let text =
        r#"{"name": "Asha", "age": 31, "tags": ["admin", "beta"], "active": true, "note": null}"#;
    let v = parse(text).unwrap();
    println!("name: {:?}", v.get("name").and_then(Json::as_str));
    println!("age: {:?}", v.get("age").and_then(Json::as_f64));
    println!(
        "first tag: {:?}",
        v.get("tags")
            .and_then(|t| t.index(0))
            .and_then(Json::as_str)
    );
    println!("missing field: {:?}", v.get("email"));

    println!("bad input: {:?}", parse(r#"{"a": 1,}"#));
    let people = r#"[{"name":"Asha","age":31},{"name":"Kiran","age":12},{"name":"Ravi","age":18}]"#;
    println!("adults: {:?}", adult_names(people));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalars() {
        assert_eq!(parse("null"), Ok(Json::Null));
        assert_eq!(parse(" true "), Ok(Json::Bool(true)));
        assert_eq!(parse("-12.5e1"), Ok(Json::Num(-125.0)));
        assert_eq!(parse(r#""hi""#), Ok(Json::Str("hi".into())));
    }

    #[test]
    fn nested_objects_and_arrays() {
        let v = parse(r#"{"a": {"b": [1, 2, {"c": "deep"}]}}"#).unwrap();
        let c = v
            .get("a")
            .and_then(|a| a.get("b"))
            .and_then(|b| b.index(2))
            .and_then(|x| x.get("c"));
        assert_eq!(c.and_then(Json::as_str), Some("deep"));
        assert_eq!(parse("[]"), Ok(Json::Arr(vec![])));
        assert_eq!(parse("{}"), Ok(Json::Obj(BTreeMap::new())));
    }

    #[test]
    fn escapes_and_unicode() {
        let v = parse(r#""line\nquote\" tab\t \u00e9 வணக்கம்""#).unwrap();
        assert_eq!(v.as_str(), Some("line\nquote\" tab\t é வணக்கம்"));
    }

    #[test]
    fn errors_say_where() {
        assert_eq!(
            parse("[1 2]"),
            Err("expected ',' or ']' at position 3".to_string())
        );
        assert!(parse(r#"{"a" 1}"#).is_err());
        assert!(parse(r#""open"#).is_err());
        assert!(parse("tru").is_err());
        assert!(parse("1 2").is_err());
    }

    #[test]
    fn adults() {
        let t = r#"[{"name":"A","age":40},{"name":"B","age":3},{"name":"C"}]"#;
        assert_eq!(adult_names(t), Ok(vec!["A".to_string()]));
        assert!(adult_names("{}").is_err());
    }
}
