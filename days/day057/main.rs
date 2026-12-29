// Day 057: JSON serialization
// Walk the value and write text: escape strings, format numbers, indent if
// pretty. A ToJson trait lets every type say how it becomes JSON.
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

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn number(n: f64) -> String {
    if !n.is_finite() {
        "null".into() // JSON has no NaN or infinity
    } else if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

pub fn to_compact(v: &Json) -> String {
    match v {
        Json::Null => "null".into(),
        Json::Bool(b) => b.to_string(),
        Json::Num(n) => number(*n),
        Json::Str(s) => escape(s),
        Json::Arr(items) => format!(
            "[{}]",
            items.iter().map(to_compact).collect::<Vec<_>>().join(",")
        ),
        Json::Obj(m) => {
            let fields: Vec<String> = m
                .iter()
                .map(|(k, v)| format!("{}:{}", escape(k), to_compact(v)))
                .collect();
            format!("{{{}}}", fields.join(","))
        }
    }
}

pub fn to_pretty(v: &Json) -> String {
    fn write(v: &Json, depth: usize, out: &mut String) {
        let pad = "  ".repeat(depth + 1);
        let close = "  ".repeat(depth);
        match v {
            Json::Arr(items) if !items.is_empty() => {
                out.push_str("[\n");
                for (i, item) in items.iter().enumerate() {
                    out.push_str(&pad);
                    write(item, depth + 1, out);
                    out.push_str(if i + 1 < items.len() { ",\n" } else { "\n" });
                }
                out.push_str(&close);
                out.push(']');
            }
            Json::Obj(m) if !m.is_empty() => {
                out.push_str("{\n");
                for (i, (k, val)) in m.iter().enumerate() {
                    out.push_str(&format!("{pad}{}: ", escape(k)));
                    write(val, depth + 1, out);
                    out.push_str(if i + 1 < m.len() { ",\n" } else { "\n" });
                }
                out.push_str(&close);
                out.push('}');
            }
            other => out.push_str(&to_compact(other)),
        }
    }
    let mut out = String::new();
    write(v, 0, &mut out);
    out
}

pub trait ToJson {
    fn to_json(&self) -> Json;
}

impl ToJson for &str {
    fn to_json(&self) -> Json {
        Json::Str(self.to_string())
    }
}
impl ToJson for String {
    fn to_json(&self) -> Json {
        Json::Str(self.clone())
    }
}
impl ToJson for u32 {
    fn to_json(&self) -> Json {
        Json::Num(*self as f64)
    }
}
impl ToJson for bool {
    fn to_json(&self) -> Json {
        Json::Bool(*self)
    }
}
impl<T: ToJson> ToJson for Vec<T> {
    fn to_json(&self) -> Json {
        Json::Arr(self.iter().map(|x| x.to_json()).collect())
    }
}
/// Exercise: None becomes null.
impl<T: ToJson> ToJson for Option<T> {
    fn to_json(&self) -> Json {
        match self {
            Some(v) => v.to_json(),
            None => Json::Null,
        }
    }
}

pub fn object(fields: Vec<(&str, Json)>) -> Json {
    Json::Obj(
        fields
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    )
}

pub struct User {
    pub id: u32,
    pub name: String,
    pub active: bool,
    pub email: Option<String>,
}

impl ToJson for User {
    fn to_json(&self) -> Json {
        object(vec![
            ("id", self.id.to_json()),
            ("name", self.name.to_json()),
            ("active", self.active.to_json()),
            ("email", self.email.to_json()),
        ])
    }
}

pub struct Order {
    pub number: u32,
    pub items: Vec<String>,
    pub total_cents: u32,
}

impl ToJson for Order {
    fn to_json(&self) -> Json {
        object(vec![
            ("number", self.number.to_json()),
            ("items", self.items.to_json()),
            ("total_cents", self.total_cents.to_json()),
        ])
    }
}

fn main() {
    let user = User {
        id: 7,
        name: "Asha \"A\" Rao".into(),
        active: true,
        email: None,
    };
    println!("{}", to_compact(&user.to_json()));

    let order = Order {
        number: 1001,
        items: vec!["pen".into(), "notebook".into()],
        total_cents: 570,
    };
    println!("{}", to_pretty(&order.to_json()));
    println!(
        "{}",
        to_compact(&Json::Arr(vec![
            Json::Num(1.5),
            Json::Num(f64::NAN),
            Json::Null
        ]))
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    // Minimal parser, just enough for round-trip checks.
    fn parse(s: &str) -> Json {
        fn value(b: &[u8], i: &mut usize) -> Json {
            while b[*i] == b' ' || b[*i] == b'\n' {
                *i += 1;
            }
            match b[*i] {
                b'n' => {
                    *i += 4;
                    Json::Null
                }
                b't' => {
                    *i += 4;
                    Json::Bool(true)
                }
                b'f' => {
                    *i += 5;
                    Json::Bool(false)
                }
                b'"' => Json::Str(string(b, i)),
                b'[' => {
                    *i += 1;
                    let mut v = Vec::new();
                    loop {
                        skip(b, i);
                        if b[*i] == b']' {
                            *i += 1;
                            return Json::Arr(v);
                        }
                        v.push(value(b, i));
                        skip(b, i);
                        if b[*i] == b',' {
                            *i += 1;
                        }
                    }
                }
                b'{' => {
                    *i += 1;
                    let mut m = BTreeMap::new();
                    loop {
                        skip(b, i);
                        if b[*i] == b'}' {
                            *i += 1;
                            return Json::Obj(m);
                        }
                        let k = string(b, i);
                        skip(b, i);
                        *i += 1; // ':'
                        let v = value(b, i);
                        m.insert(k, v);
                        skip(b, i);
                        if b[*i] == b',' {
                            *i += 1;
                        }
                    }
                }
                _ => {
                    let start = *i;
                    while *i < b.len() && (b[*i] == b'-' || b[*i] == b'.' || b[*i].is_ascii_digit())
                    {
                        *i += 1;
                    }
                    Json::Num(std::str::from_utf8(&b[start..*i]).unwrap().parse().unwrap())
                }
            }
        }
        fn skip(b: &[u8], i: &mut usize) {
            while b[*i] == b' ' || b[*i] == b'\n' {
                *i += 1;
            }
        }
        fn string(b: &[u8], i: &mut usize) -> String {
            *i += 1;
            let mut out = Vec::new();
            while b[*i] != b'"' {
                if b[*i] == b'\\' {
                    *i += 1;
                    out.push(match b[*i] {
                        b'n' => b'\n',
                        b't' => b'\t',
                        b'r' => b'\r',
                        other => other,
                    });
                } else {
                    out.push(b[*i]);
                }
                *i += 1;
            }
            *i += 1;
            String::from_utf8(out).unwrap()
        }
        value(s.as_bytes(), &mut 0)
    }

    #[test]
    fn escaping() {
        assert_eq!(escape("say \"hi\"\n"), r#""say \"hi\"\n""#);
        assert_eq!(escape("a\\b"), r#""a\\b""#);
        assert_eq!(escape("\u{1}"), r#""\u0001""#);
    }

    #[test]
    fn numbers() {
        assert_eq!(to_compact(&Json::Num(3.0)), "3");
        assert_eq!(to_compact(&Json::Num(2.5)), "2.5");
        assert_eq!(to_compact(&Json::Num(f64::INFINITY)), "null");
    }

    #[test]
    fn user_compact_and_option() {
        let mut u = User {
            id: 1,
            name: "Ravi".into(),
            active: false,
            email: None,
        };
        assert_eq!(
            to_compact(&u.to_json()),
            r#"{"active":false,"email":null,"id":1,"name":"Ravi"}"#
        );
        u.email = Some("ravi@example.com".into());
        assert!(to_compact(&u.to_json()).contains(r#""email":"ravi@example.com""#));
    }

    #[test]
    fn pretty_layout() {
        let o = Order {
            number: 2,
            items: vec!["a".into()],
            total_cents: 5,
        };
        assert_eq!(
            to_pretty(&o.to_json()),
            "{\n  \"items\": [\n    \"a\"\n  ],\n  \"number\": 2,\n  \"total_cents\": 5\n}"
        );
        assert_eq!(to_pretty(&Json::Arr(vec![])), "[]");
    }

    #[test]
    fn round_trip_compact_and_pretty() {
        let o = Order {
            number: 9,
            items: vec!["tab\there".into(), "quote\"".into()],
            total_cents: 1234,
        };
        let v = o.to_json();
        assert_eq!(parse(&to_compact(&v)), v);
        assert_eq!(parse(&to_pretty(&v)), v);
    }
}
