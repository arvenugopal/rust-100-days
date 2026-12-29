// Day 077: Max-step guards
// Every way an agent can get stuck gets a limit and a named stop reason:
// too many steps, the same call twice in a row, repeated bad output, too many tools.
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

#[derive(Debug, Clone, Copy)]
pub struct Guards {
    pub max_steps: usize,
    pub max_tool_calls: usize,
    pub max_bad_outputs: usize,
    pub max_same_tool: usize, // exercise
}

impl Default for Guards {
    fn default() -> Self {
        Guards {
            max_steps: 8,
            max_tool_calls: 5,
            max_bad_outputs: 2,
            max_same_tool: 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stop {
    Answered,
    MaxSteps,
    ToolBudget,
    RepeatedCall(String),
    BadOutput,
    ToolOveruse(String),
}

#[derive(Debug)]
pub struct Outcome {
    pub stop: Stop,
    pub answer: Option<String>,
    pub tool_calls: usize,
    pub transcript: Vec<String>,
}

pub fn run_guarded(question: &str, model: &mut dyn Model, tools: &Registry, g: Guards) -> Outcome {
    let mut transcript = vec![question.to_string()];
    let mut tool_calls = 0;
    let mut bad_in_a_row = 0;
    let mut last_call: Option<(String, Args)> = None;
    let mut per_tool: BTreeMap<String, usize> = BTreeMap::new();
    let finish = |stop, answer, tool_calls, transcript| Outcome {
        stop,
        answer,
        tool_calls,
        transcript,
    };

    for _ in 0..g.max_steps {
        let output = model.next(&transcript);
        transcript.push(output.clone());
        match parse_action(&output) {
            Ok(Action::Answer(text)) => {
                return finish(Stop::Answered, Some(text), tool_calls, transcript)
            }
            Ok(Action::Call { tool, args }) => {
                bad_in_a_row = 0;
                if last_call.as_ref() == Some(&(tool.clone(), args.clone())) {
                    return finish(Stop::RepeatedCall(tool), None, tool_calls, transcript);
                }
                if tool_calls >= g.max_tool_calls {
                    return finish(Stop::ToolBudget, None, tool_calls, transcript);
                }
                let count = per_tool.entry(tool.clone()).or_insert(0);
                *count += 1;
                if *count > g.max_same_tool {
                    return finish(Stop::ToolOveruse(tool), None, tool_calls, transcript);
                }
                tool_calls += 1;
                let result = tools.call(&tool, &args);
                transcript.push(match result {
                    Ok(v) => format!("RESULT {v}"),
                    Err(e) => format!("ERROR {e}"),
                });
                last_call = Some((tool, args));
            }
            Err(e) => {
                bad_in_a_row += 1;
                if bad_in_a_row >= g.max_bad_outputs {
                    return finish(Stop::BadOutput, None, tool_calls, transcript);
                }
                transcript.push(format!("ERROR could not understand: {e}"));
            }
        }
    }
    finish(Stop::MaxSteps, None, tool_calls, transcript)
}

pub fn explain(stop: &Stop) -> String {
    match stop {
        Stop::Answered => "answered".into(),
        Stop::MaxSteps => "ran out of steps".into(),
        Stop::ToolBudget => "used up its tool budget".into(),
        Stop::RepeatedCall(t) => format!("repeated the same {t} call"),
        Stop::BadOutput => "kept giving output it couldn't parse".into(),
        Stop::ToolOveruse(t) => format!("called {t} too many times"),
    }
}

fn main() {
    let tools = default_registry();
    let cases: Vec<(&str, Vec<&str>)> = vec![
        ("normal", vec!["CALL add a=1 b=2", "ANSWER 3"]),
        ("stuck", vec!["CALL add a=1 b=2", "CALL add a=1 b=2"]),
        ("rambling", vec!["hmm", "well", "ANSWER x"]),
        (
            "busy",
            vec![
                "CALL add a=1 b=1",
                "CALL add a=1 b=2",
                "CALL add a=1 b=3",
                "CALL add a=1 b=4",
            ],
        ),
    ];
    for (name, outputs) in cases {
        let o = run_guarded(
            "q",
            &mut ScriptedModel::new(&outputs),
            &tools,
            Guards::default(),
        );
        println!(
            "{name}: {} ({} tool calls, answer {:?})",
            explain(&o.stop),
            o.tool_calls,
            o.answer
        );
    }
    let o = run_guarded(
        "what is 4 times 5",
        &mut RuleModel,
        &tools,
        Guards::default(),
    );
    println!("real question: {} -> {:?}", explain(&o.stop), o.answer);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(outputs: &[&str], g: Guards) -> Outcome {
        run_guarded(
            "q",
            &mut ScriptedModel::new(outputs),
            &default_registry(),
            g,
        )
    }

    #[test]
    fn answers_normally() {
        let o = run(&["CALL add a=1 b=2", "ANSWER 3"], Guards::default());
        assert_eq!(
            (o.stop, o.answer.as_deref(), o.tool_calls),
            (Stop::Answered, Some("3"), 1)
        );
    }

    #[test]
    fn repeated_identical_call_stops() {
        let o = run(&["CALL add a=1 b=2", "CALL add a=1 b=2"], Guards::default());
        assert_eq!(o.stop, Stop::RepeatedCall("add".into()));
        assert_eq!(o.tool_calls, 1, "the repeat was not run");
    }

    #[test]
    fn bad_output_limit() {
        let o = run(&["?", "??", "ANSWER late"], Guards::default());
        assert_eq!(o.stop, Stop::BadOutput);
        let o = run(&["?", "ANSWER fine"], Guards::default());
        assert_eq!(o.stop, Stop::Answered, "one bad output is forgiven");
    }

    #[test]
    fn tool_budget_and_max_steps() {
        let calls: Vec<String> = (0..10)
            .map(|i| format!("CALL word_count text=w{i}"))
            .collect();
        let calls: Vec<&str> = calls.iter().map(String::as_str).collect();
        let g = Guards {
            max_tool_calls: 2,
            max_same_tool: 99,
            ..Guards::default()
        };
        assert_eq!(run(&calls, g).stop, Stop::ToolBudget);
        let g = Guards {
            max_steps: 3,
            max_tool_calls: 99,
            max_same_tool: 99,
            ..Guards::default()
        };
        assert_eq!(run(&calls, g).stop, Stop::MaxSteps);
    }

    #[test]
    fn same_tool_overuse() {
        let o = run(
            &[
                "CALL add a=1 b=1",
                "CALL add a=1 b=2",
                "CALL multiply a=2 b=2",
                "CALL add a=1 b=3",
                "CALL add a=1 b=4",
            ],
            Guards::default(),
        );
        assert_eq!(o.stop, Stop::ToolOveruse("add".into()));
        assert_eq!(o.tool_calls, 4);
    }
}
