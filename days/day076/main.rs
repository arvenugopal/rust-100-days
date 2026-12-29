// Day 076: Agent step loop
// Ask the model, run the tool it picks, add the result to the transcript, and
// repeat until it answers or the step limit is hit.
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

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Answer(String),
    Call { tool: String, args: Args },
}

/// Parses model output. Two shapes are understood:
///   CALL <tool> key=value key=value
///   ANSWER <text>
pub fn parse_action(output: &str) -> Result<Action, String> {
    let output = output.trim();
    if let Some(text) = output.strip_prefix("ANSWER ") {
        return Ok(Action::Answer(text.trim().to_string()));
    }
    if let Some(rest) = output.strip_prefix("CALL ") {
        let mut parts = rest.split_whitespace();
        let tool = parts.next().ok_or("CALL needs a tool name")?.to_string();
        let mut args = Args::new();
        for p in parts {
            let (k, v) = p
                .split_once('=')
                .ok_or(format!("bad argument {p:?}, expected key=value"))?;
            args.insert(k.to_string(), v.replace('_', " "));
        }
        return Ok(Action::Call { tool, args });
    }
    Err(format!("could not understand model output: {output:?}"))
}

pub trait Model {
    /// Sees the conversation so far and returns its next output as text.
    fn next(&mut self, transcript: &[String]) -> String;
}

/// A rule-based stand-in for a real model: the same input always gives the
/// same output, so agent code can be tested without network or cost.
pub struct RuleModel;

impl Model for RuleModel {
    fn next(&mut self, transcript: &[String]) -> String {
        let question = transcript.first().map(String::as_str).unwrap_or("");
        let last = transcript.last().map(String::as_str).unwrap_or("");
        if let Some(result) = last.strip_prefix("RESULT ") {
            return format!("ANSWER The answer is {result}.");
        }
        if let Some(err) = last.strip_prefix("ERROR ") {
            return format!("ANSWER Sorry, I could not do that: {err}");
        }
        let nums: Vec<&str> = question
            .split(|c: char| !c.is_ascii_digit() && c != '.')
            .filter(|s| !s.is_empty())
            .collect();
        let q = question.to_lowercase();
        if (q.contains("plus") || q.contains("add")) && nums.len() == 2 {
            format!("CALL add a={} b={}", nums[0], nums[1])
        } else if (q.contains("times") || q.contains("multiply")) && nums.len() == 2 {
            format!("CALL multiply a={} b={}", nums[0], nums[1])
        } else if let Some(text) = q
            .split_once("how many words in ")
            .map(|(_, t)| t.trim_end_matches('?'))
        {
            format!("CALL word_count text={}", text.replace(' ', "_"))
        } else {
            "ANSWER I can add, multiply and count words.".to_string()
        }
    }
}

/// Replays fixed outputs in order: handy for testing exact agent paths.
pub struct ScriptedModel {
    pub outputs: Vec<String>,
    pub calls: usize,
}

impl ScriptedModel {
    pub fn new(outputs: &[&str]) -> Self {
        ScriptedModel {
            outputs: outputs.iter().map(|s| s.to_string()).collect(),
            calls: 0,
        }
    }
}

impl Model for ScriptedModel {
    fn next(&mut self, _transcript: &[String]) -> String {
        let out = self
            .outputs
            .get(self.calls)
            .cloned()
            .unwrap_or_else(|| "ANSWER (script ended)".into());
        self.calls += 1;
        out
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Called {
        tool: String,
        args: Args,
        result: Result<String, String>,
    },
    Unparsed(String), // exercise
    Answered(String),
}

#[derive(Debug)]
pub struct Run {
    pub answer: Option<String>,
    pub steps: Vec<Step>,
    pub transcript: Vec<String>,
}

pub fn run_agent(question: &str, model: &mut dyn Model, tools: &Registry, max_steps: usize) -> Run {
    let mut transcript = vec![question.to_string()];
    let mut steps = Vec::new();
    for _ in 0..max_steps {
        let output = model.next(&transcript);
        transcript.push(output.clone());
        match parse_action(&output) {
            Ok(Action::Answer(text)) => {
                steps.push(Step::Answered(text.clone()));
                return Run {
                    answer: Some(text),
                    steps,
                    transcript,
                };
            }
            Ok(Action::Call { tool, args }) => {
                let result = tools.call(&tool, &args);
                transcript.push(match &result {
                    Ok(v) => format!("RESULT {v}"),
                    Err(e) => format!("ERROR {e}"),
                });
                steps.push(Step::Called { tool, args, result });
            }
            Err(e) => {
                // exercise: tell the model and let it try again
                transcript.push(format!("ERROR could not understand: {e}"));
                steps.push(Step::Unparsed(output));
            }
        }
    }
    Run {
        answer: None,
        steps,
        transcript,
    }
}

fn main() {
    let tools = default_registry();
    for q in [
        "what is 12 plus 30",
        "what is 1.5 times 4",
        "how many words in rust is fun?",
        "tell me a joke",
    ] {
        let run = run_agent(q, &mut RuleModel, &tools, 5);
        println!("{q:?} -> {:?} in {} steps", run.answer, run.steps.len());
    }

    let mut script = ScriptedModel::new(&[
        "CALL divide a=1 b=2",
        "CALL multiply a=1 b=0.5",
        "ANSWER half",
    ]);
    let run = run_agent("what is 1 divided by 2", &mut script, &tools, 5);
    for line in &run.transcript {
        println!("  {line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_then_answer() {
        let run = run_agent("what is 2 plus 3", &mut RuleModel, &default_registry(), 5);
        assert_eq!(run.answer.as_deref(), Some("The answer is 5."));
        assert_eq!(run.steps.len(), 2);
        assert_eq!(
            run.transcript,
            vec![
                "what is 2 plus 3",
                "CALL add a=2 b=3",
                "RESULT 5",
                "ANSWER The answer is 5."
            ]
        );
    }

    #[test]
    fn direct_answer_needs_no_tool() {
        let run = run_agent("hi", &mut RuleModel, &default_registry(), 5);
        assert_eq!(run.steps.len(), 1);
        assert!(matches!(run.steps[0], Step::Answered(_)));
    }

    #[test]
    fn errors_are_fed_back() {
        let mut m = ScriptedModel::new(&["CALL nope", "ANSWER fine"]);
        let run = run_agent("q", &mut m, &default_registry(), 5);
        assert_eq!(run.transcript[2], "ERROR unknown tool nope");
        assert_eq!(run.answer.as_deref(), Some("fine"));
    }

    #[test]
    fn step_limit_stops_the_loop() {
        let mut m = ScriptedModel::new(&["CALL add a=1 b=1"; 10]);
        let run = run_agent("q", &mut m, &default_registry(), 3);
        assert_eq!(run.answer, None);
        assert_eq!(run.steps.len(), 3);
    }

    #[test]
    fn unparsed_output_gets_another_try() {
        let mut m = ScriptedModel::new(&["umm let me think", "ANSWER ok"]);
        let run = run_agent("q", &mut m, &default_registry(), 5);
        assert!(matches!(&run.steps[0], Step::Unparsed(s) if s == "umm let me think"));
        assert!(run.transcript[2].starts_with("ERROR could not understand"));
        assert_eq!(run.answer.as_deref(), Some("ok"));
    }
}
