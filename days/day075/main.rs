// Day 075: Deterministic mock LLM
// Put the model behind a trait. Tests use a rule-based or scripted mock: fast,
// free and identical every run. Outputs are parsed into a typed Action.
use std::collections::BTreeMap;

pub type Args = BTreeMap<String, String>;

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
        } else if q.contains("minus") && nums.len() == 2 {
            format!("CALL subtract a={} b={}", nums[0], nums[1]) // exercise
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

fn main() {
    let mut model = RuleModel;
    for q in [
        "what is 2 plus 3",
        "what is 6 times 7",
        "how many words in the cat sat down?",
        "what is 10 minus 4",
        "hello",
    ] {
        let out = model.next(&[q.to_string()]);
        println!("{q:?}\n  -> {out}\n  -> {:?}", parse_action(&out));
    }
    let after_tool = model.next(&[
        "what is 2 plus 3".into(),
        "CALL add a=2 b=3".into(),
        "RESULT 5".into(),
    ]);
    println!("after the tool result: {after_tool}");

    let mut script = ScriptedModel::new(&["CALL add a=1 b=1", "ANSWER two"]);
    println!(
        "{} | {} | {}",
        script.next(&[]),
        script.next(&[]),
        script.next(&[])
    );
    println!("{:?}", parse_action("maybe add them?"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_both_shapes() {
        assert_eq!(
            parse_action("ANSWER  hi there "),
            Ok(Action::Answer("hi there".into()))
        );
        let mut a = Args::new();
        a.insert("text".into(), "two words".into());
        assert_eq!(
            parse_action("CALL word_count text=two_words"),
            Ok(Action::Call {
                tool: "word_count".into(),
                args: a
            })
        );
    }

    #[test]
    fn rejects_bad_output() {
        assert!(parse_action("I think 5").is_err());
        assert!(parse_action("CALL").is_err());
        assert!(parse_action("CALL add a").is_err());
    }

    #[test]
    fn rule_model_is_deterministic() {
        let t = vec!["what is 2 plus 3".to_string()];
        assert_eq!(RuleModel.next(&t), "CALL add a=2 b=3");
        assert_eq!(RuleModel.next(&t), RuleModel.next(&t));
    }

    #[test]
    fn answers_after_result_or_error() {
        let t = vec!["q".into(), "RESULT 42".into()];
        assert_eq!(RuleModel.next(&t), "ANSWER The answer is 42.");
        let t = vec!["q".into(), "ERROR unknown tool".into()];
        assert!(RuleModel.next(&t).starts_with("ANSWER Sorry"));
    }

    #[test]
    fn scripted_replays_then_ends() {
        let mut s = ScriptedModel::new(&["ANSWER a"]);
        assert_eq!(s.next(&[]), "ANSWER a");
        assert_eq!(s.next(&[]), "ANSWER (script ended)");
        assert_eq!(s.calls, 2);
    }

    #[test]
    fn subtraction() {
        let out = RuleModel.next(&["what is 10 minus 4".into()]);
        assert_eq!(out, "CALL subtract a=10 b=4");
        assert!(matches!(parse_action(&out), Ok(Action::Call { tool, .. }) if tool == "subtract"));
    }
}
