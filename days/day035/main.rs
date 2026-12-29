// Day 035: Default Trait Methods
// A trait method can have a body. Every implementer gets it for free and may
// override it. Default methods can call the required methods, so a small
// required surface gives a large useful API.

pub trait Tool {
    // Required:
    fn name(&self) -> &str;
    fn run(&self, input: &str) -> Result<String, String>;

    // Provided (default) methods:
    fn description(&self) -> String {
        format!("tool '{}'", self.name())
    }

    fn max_input_len(&self) -> usize {
        1_000
    }

    /// Validates input, then runs. Implementers rarely need to touch this.
    fn call(&self, input: &str) -> Result<String, String> {
        if input.trim().is_empty() {
            return Err(format!("{}: empty input", self.name()));
        }
        if input.len() > self.max_input_len() {
            return Err(format!("{}: input too long", self.name()));
        }
        self.run(input)
    }
}

pub struct Upper;
pub struct WordCount;

impl Tool for Upper {
    fn name(&self) -> &str {
        "upper"
    }
    fn run(&self, input: &str) -> Result<String, String> {
        Ok(input.to_uppercase())
    }
}

impl Tool for WordCount {
    fn name(&self) -> &str {
        "word_count"
    }
    fn run(&self, input: &str) -> Result<String, String> {
        Ok(input.split_whitespace().count().to_string())
    }
    // Override two defaults.
    fn description(&self) -> String {
        "counts words separated by whitespace".to_string()
    }
    fn max_input_len(&self) -> usize {
        20
    }
}

/// Exercise: a Hostname tool that only overrides `run`, and fails for text with spaces.
pub struct Hostname;

impl Tool for Hostname {
    fn name(&self) -> &str {
        "hostname"
    }
    fn run(&self, input: &str) -> Result<String, String> {
        let h = input.trim();
        if h.contains(char::is_whitespace) {
            Err("hostname cannot contain spaces".into())
        } else {
            Ok(h.to_lowercase())
        }
    }
}

fn main() {
    let tools: Vec<Box<dyn Tool>> = vec![Box::new(Upper), Box::new(WordCount), Box::new(Hostname)];
    for t in &tools {
        println!("{}: {}", t.name(), t.description());
    }
    println!("{:?}", tools[0].call("show ip route"));
    println!(
        "{:?}",
        tools[1].call("this sentence is far too long for the tool")
    );
    println!("{:?}", tools[2].call("  Core-01 "));
    println!("{:?}", tools[2].call("   "));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_overrides() {
        assert_eq!(Upper.description(), "tool 'upper'");
        assert_eq!(
            WordCount.description(),
            "counts words separated by whitespace"
        );
        assert_eq!(Upper.max_input_len(), 1_000);
    }

    #[test]
    fn call_validates_before_run() {
        assert_eq!(Upper.call("ok"), Ok("OK".into()));
        assert_eq!(Upper.call(" "), Err("upper: empty input".into()));
        assert_eq!(
            WordCount.call(&"a ".repeat(20)),
            Err("word_count: input too long".into())
        );
        assert_eq!(WordCount.call("a b c"), Ok("3".into()));
    }

    #[test]
    fn hostname_tool() {
        assert_eq!(Hostname.call(" Edge-1 "), Ok("edge-1".into()));
        assert!(Hostname.call("edge 1").is_err());
    }
}
