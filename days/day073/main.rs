// Day 073: Tool schema definitions
// One Rust value describes a tool for the model (as JSON Schema) and is also
// used to check the arguments the model sends back.
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    String,
    Integer { min: Option<i64>, max: Option<i64> },
    Number,
    Boolean,
    Enum(Vec<&'static str>), // exercise
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: &'static str,
    pub kind: Kind,
    pub description: &'static str,
    pub required: bool,
}

#[derive(Debug, Clone)]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub params: Vec<Param>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Str(String),
    Int(i64),
    Num(f64),
    Bool(bool),
}

fn q(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn to_json_schema(spec: &ToolSpec) -> String {
    let props: Vec<String> = spec
        .params
        .iter()
        .map(|p| {
            let mut fields = vec![];
            match &p.kind {
                Kind::String => fields.push("\"type\":\"string\"".to_string()),
                Kind::Number => fields.push("\"type\":\"number\"".to_string()),
                Kind::Boolean => fields.push("\"type\":\"boolean\"".to_string()),
                Kind::Integer { min, max } => {
                    fields.push("\"type\":\"integer\"".to_string());
                    if let Some(m) = min {
                        fields.push(format!("\"minimum\":{m}"));
                    }
                    if let Some(m) = max {
                        fields.push(format!("\"maximum\":{m}"));
                    }
                }
                Kind::Enum(options) => {
                    fields.push("\"type\":\"string\"".to_string());
                    let opts: Vec<String> = options.iter().map(|o| q(o)).collect();
                    fields.push(format!("\"enum\":[{}]", opts.join(",")));
                }
            }
            fields.push(format!("\"description\":{}", q(p.description)));
            format!("{}:{{{}}}", q(p.name), fields.join(","))
        })
        .collect();
    let required: Vec<String> = spec
        .params
        .iter()
        .filter(|p| p.required)
        .map(|p| q(p.name))
        .collect();
    format!(
        "{{\"name\":{},\"description\":{},\"input_schema\":{{\"type\":\"object\",\"properties\":{{{}}},\"required\":[{}],\"additionalProperties\":false}}}}",
        q(spec.name),
        q(spec.description),
        props.join(","),
        required.join(",")
    )
}

/// Checks arguments against the spec and lists every problem found.
pub fn validate(spec: &ToolSpec, args: &BTreeMap<String, Value>) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    for p in &spec.params {
        match args.get(p.name) {
            None if p.required => problems.push(format!("{} is required", p.name)),
            None => {}
            Some(v) => {
                let ok = match (&p.kind, v) {
                    (Kind::String, Value::Str(_)) | (Kind::Boolean, Value::Bool(_)) => true,
                    (Kind::Number, Value::Num(_) | Value::Int(_)) => true,
                    (Kind::Integer { min, max }, Value::Int(n)) => {
                        if min.is_some_and(|m| *n < m) || max.is_some_and(|m| *n > m) {
                            problems.push(format!("{} is out of range: {n}", p.name));
                        }
                        true
                    }
                    (Kind::Enum(options), Value::Str(s)) => {
                        if !options.contains(&s.as_str()) {
                            problems.push(format!(
                                "{} must be one of {}, got {s:?}",
                                p.name,
                                options.join(", ")
                            ));
                        }
                        true
                    }
                    _ => false,
                };
                if !ok {
                    problems.push(format!("{} has the wrong type", p.name));
                }
            }
        }
    }
    for key in args.keys() {
        if !spec.params.iter().any(|p| p.name == key) {
            problems.push(format!("unknown argument {key}"));
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

pub fn convert_spec() -> ToolSpec {
    ToolSpec {
        name: "convert_temperature",
        description: "Convert a temperature between Celsius and Fahrenheit.",
        params: vec![
            Param {
                name: "value",
                kind: Kind::Number,
                description: "The temperature to convert.",
                required: true,
            },
            Param {
                name: "unit",
                kind: Kind::Enum(vec!["C", "F"]),
                description: "Unit of `value`: C or F.",
                required: true,
            },
            Param {
                name: "decimals",
                kind: Kind::Integer {
                    min: Some(0),
                    max: Some(4),
                },
                description: "Decimal places in the answer (0 to 4).",
                required: false,
            },
        ],
    }
}

pub fn args(pairs: &[(&str, Value)]) -> BTreeMap<String, Value> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.clone()))
        .collect()
}

fn main() {
    let spec = convert_spec();
    println!("{}", to_json_schema(&spec));

    let good = args(&[
        ("value", Value::Num(36.6)),
        ("unit", Value::Str("C".into())),
    ]);
    println!("good: {:?}", validate(&spec, &good));

    let bad = args(&[
        ("value", Value::Str("hot".into())),
        ("unit", Value::Str("K".into())),
        ("decimals", Value::Int(9)),
        ("colour", Value::Bool(true)),
    ]);
    match validate(&spec, &bad) {
        Ok(()) => println!("unexpected"),
        Err(problems) => problems.iter().for_each(|p| println!("  problem: {p}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_shape() {
        let s = to_json_schema(&convert_spec());
        assert!(s.starts_with("{\"name\":\"convert_temperature\""));
        assert!(s.contains("\"required\":[\"value\",\"unit\"]"));
        assert!(s.contains("\"minimum\":0,\"maximum\":4"));
        assert!(s.contains("\"enum\":[\"C\",\"F\"]"));
    }

    #[test]
    fn valid_args_pass() {
        let a = args(&[
            ("value", Value::Int(100)),
            ("unit", Value::Str("F".into())),
            ("decimals", Value::Int(1)),
        ]);
        assert_eq!(validate(&convert_spec(), &a), Ok(()));
    }

    #[test]
    fn every_problem_is_listed() {
        let a = args(&[("unit", Value::Int(1)), ("extra", Value::Bool(true))]);
        let p = validate(&convert_spec(), &a).unwrap_err();
        assert_eq!(
            p,
            vec![
                "value is required",
                "unit has the wrong type",
                "unknown argument extra"
            ]
        );
    }

    #[test]
    fn ranges_and_enums() {
        let a = args(&[
            ("value", Value::Num(1.0)),
            ("unit", Value::Str("K".into())),
            ("decimals", Value::Int(-1)),
        ]);
        let p = validate(&convert_spec(), &a).unwrap_err();
        assert!(p[0].starts_with("unit must be one of C, F"));
        assert_eq!(p[1], "decimals is out of range: -1");
    }
}
