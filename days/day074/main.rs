// Day 074: Tool registry
// Every tool implements one trait. The registry finds a tool by name, lists
// tools for the model, and turns mistakes into readable errors.
use std::collections::BTreeMap;

/// Arguments arrive as text key/value pairs, as a model would send them.
pub type Args = BTreeMap<String, String>;

pub trait Tool {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn call(&self, args: &Args) -> Result<String, String>;
}

fn number(args: &Args, key: &str) -> Result<f64, String> {
    let raw = args.get(key).ok_or(format!("missing argument {key}"))?;
    raw.trim()
        .parse()
        .map_err(|_| format!("{key} must be a number, got {raw:?}"))
}

pub struct Add;
impl Tool for Add {
    fn name(&self) -> &'static str {
        "add"
    }
    fn description(&self) -> &'static str {
        "Add two numbers a and b."
    }
    fn call(&self, args: &Args) -> Result<String, String> {
        Ok((number(args, "a")? + number(args, "b")?).to_string())
    }
}

pub struct Multiply;
impl Tool for Multiply {
    fn name(&self) -> &'static str {
        "multiply"
    }
    fn description(&self) -> &'static str {
        "Multiply two numbers a and b."
    }
    fn call(&self, args: &Args) -> Result<String, String> {
        Ok((number(args, "a")? * number(args, "b")?).to_string())
    }
}

pub struct WordCount;
impl Tool for WordCount {
    fn name(&self) -> &'static str {
        "word_count"
    }
    fn description(&self) -> &'static str {
        "Count the words in text."
    }
    fn call(&self, args: &Args) -> Result<String, String> {
        let text = args.get("text").ok_or("missing argument text")?;
        Ok(text.split_whitespace().count().to_string())
    }
}

#[derive(Default)]
pub struct Registry {
    tools: BTreeMap<&'static str, Box<dyn Tool>>,
}

impl Registry {
    pub fn register(&mut self, tool: Box<dyn Tool>) -> Result<(), String> {
        let name = tool.name();
        if self.tools.contains_key(name) {
            return Err(format!("tool {name} is already registered"));
        }
        self.tools.insert(name, tool);
        Ok(())
    }

    pub fn call(&self, name: &str, args: &Args) -> Result<String, String> {
        let tool = self.tools.get(name).ok_or(format!("unknown tool {name}"))?;
        tool.call(args)
    }

    pub fn names(&self) -> Vec<&'static str> {
        self.tools.keys().copied().collect()
    }

    pub fn describe(&self) -> String {
        self.tools
            .values()
            .map(|t| format!("- {}: {}", t.name(), t.description()))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

pub fn args(pairs: &[(&str, &str)]) -> Args {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

pub fn default_registry() -> Registry {
    let mut r = Registry::default();
    r.register(Box::new(Add)).unwrap();
    r.register(Box::new(Multiply)).unwrap();
    r.register(Box::new(WordCount)).unwrap();
    r
}

/// Exercise: reverse text by characters.
pub struct Reverse;
impl Tool for Reverse {
    fn name(&self) -> &'static str {
        "reverse"
    }
    fn description(&self) -> &'static str {
        "Reverse the characters of text."
    }
    fn call(&self, args: &Args) -> Result<String, String> {
        Ok(args
            .get("text")
            .ok_or("missing argument text")?
            .chars()
            .rev()
            .collect())
    }
}

fn main() {
    let mut reg = default_registry();
    reg.register(Box::new(Reverse)).unwrap();
    println!("tools:\n{}", reg.describe());

    println!("{:?}", reg.call("add", &args(&[("a", "2"), ("b", "40")])));
    println!(
        "{:?}",
        reg.call("word_count", &args(&[("text", "the cat sat on the mat")]))
    );
    println!("{:?}", reg.call("reverse", &args(&[("text", "stressed")])));
    println!("{:?}", reg.call("divide", &args(&[])));
    println!("{:?}", reg.call("add", &args(&[("a", "two"), ("b", "3")])));
    println!("{:?}", reg.register(Box::new(Add)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_by_name() {
        let r = default_registry();
        assert_eq!(
            r.call("multiply", &args(&[("a", "6"), ("b", "7")])),
            Ok("42".into())
        );
        assert_eq!(
            r.call("word_count", &args(&[("text", " a b  c ")])),
            Ok("3".into())
        );
    }

    #[test]
    fn readable_errors() {
        let r = default_registry();
        assert_eq!(r.call("nope", &args(&[])), Err("unknown tool nope".into()));
        assert_eq!(
            r.call("add", &args(&[("a", "1")])),
            Err("missing argument b".into())
        );
        assert_eq!(
            r.call("add", &args(&[("a", "x"), ("b", "1")])),
            Err("a must be a number, got \"x\"".into())
        );
    }

    #[test]
    fn duplicates_rejected() {
        let mut r = default_registry();
        assert!(r.register(Box::new(Add)).is_err());
        assert_eq!(r.names(), vec!["add", "multiply", "word_count"]);
    }

    #[test]
    fn reverse_and_sorted_description() {
        let mut r = default_registry();
        r.register(Box::new(Reverse)).unwrap();
        assert_eq!(
            r.call("reverse", &args(&[("text", "abc")])),
            Ok("cba".into())
        );
        let text = r.describe();
        let names: Vec<&str> = text
            .lines()
            .map(|l| l[2..].split(':').next().unwrap())
            .collect();
        assert_eq!(names, vec!["add", "multiply", "reverse", "word_count"]);
    }
}
