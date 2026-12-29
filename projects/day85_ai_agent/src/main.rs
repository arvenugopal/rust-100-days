//! Capstone 1: a tool-calling agent loop.
//!
//! The "model" is a trait, so a real LLM client and a deterministic test model
//! plug into the same loop. Every tool result goes back into the history, and
//! the model decides the next step from that history.

use std::fmt;

/// One entry in the conversation the model sees.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    User(String),
    ToolCall { name: String, arg: String },
    ToolResult { name: String, output: String },
    ToolError { name: String, error: String },
    Final(String),
}

/// What the model wants to do next.
#[derive(Debug, Clone, PartialEq)]
pub enum AgentStep {
    ToolCall { name: String, arg: String },
    Final(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum AgentError {
    UnknownTool(String),
    MaxStepsExceeded(usize),
}

impl fmt::Display for AgentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AgentError::UnknownTool(name) => write!(f, "unknown tool: {name}"),
            AgentError::MaxStepsExceeded(n) => write!(f, "max steps exceeded ({n})"),
        }
    }
}

/// Anything that can choose the next step from the history: an LLM client or a test double.
pub trait Model {
    fn next_step(&mut self, history: &[Message]) -> AgentStep;
}

/// Tools the agent may call. Anything not listed here is rejected before it runs.
pub const TOOLS: &[&str] = &["calculator"];

pub fn run_tool(name: &str, arg: &str) -> Result<Result<String, String>, AgentError> {
    match name {
        "calculator" => Ok(calculator::evaluate(arg).map(format_number)),
        _ => Err(AgentError::UnknownTool(name.to_string())),
    }
}

fn format_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// The agent loop. Tool failures (bad input, divide by zero) go back to the model as
/// observations so it can recover; an unknown tool or a blown step budget stops the run.
pub fn run_agent(
    model: &mut dyn Model,
    question: &str,
    max_steps: usize,
) -> Result<(String, Vec<Message>), AgentError> {
    let mut history = vec![Message::User(question.to_string())];
    for _ in 0..max_steps {
        match model.next_step(&history) {
            AgentStep::Final(answer) => {
                history.push(Message::Final(answer.clone()));
                return Ok((answer, history));
            }
            AgentStep::ToolCall { name, arg } => {
                if !TOOLS.contains(&name.as_str()) {
                    return Err(AgentError::UnknownTool(name));
                }
                history.push(Message::ToolCall {
                    name: name.clone(),
                    arg: arg.clone(),
                });
                match run_tool(&name, &arg)? {
                    Ok(output) => history.push(Message::ToolResult { name, output }),
                    Err(error) => history.push(Message::ToolError { name, error }),
                }
            }
        }
    }
    Err(AgentError::MaxStepsExceeded(max_steps))
}

/// Deterministic stand-in for an LLM: send any arithmetic in the question to the
/// calculator, then answer from the tool's result.
pub struct RuleModel;

impl Model for RuleModel {
    fn next_step(&mut self, history: &[Message]) -> AgentStep {
        match history.last() {
            Some(Message::User(q)) => match extract_expression(q) {
                Some(expr) => AgentStep::ToolCall {
                    name: "calculator".into(),
                    arg: expr,
                },
                None => AgentStep::Final("I have no tool for that question.".into()),
            },
            Some(Message::ToolResult { output, .. }) => {
                AgentStep::Final(format!("The answer is {output}."))
            }
            Some(Message::ToolError { error, .. }) => {
                AgentStep::Final(format!("I could not work that out: {error}."))
            }
            _ => AgentStep::Final("Nothing to do.".into()),
        }
    }
}

/// Pull the arithmetic part out of a question like "What is (2 + 3) * 4?".
pub fn extract_expression(question: &str) -> Option<String> {
    let expr: String = question
        .chars()
        .filter(|c| c.is_ascii_digit() || "+-*/(). ".contains(*c))
        .collect();
    let expr = expr.trim().trim_end_matches('.').trim().to_string();
    if expr.chars().any(|c| c.is_ascii_digit()) {
        Some(expr)
    } else {
        None
    }
}

pub mod calculator {
    //! Recursive-descent parser for + - * / with precedence, parentheses and unary minus.

    pub fn evaluate(input: &str) -> Result<f64, String> {
        let tokens = tokenize(input)?;
        if tokens.is_empty() {
            return Err("empty expression".into());
        }
        let mut parser = Parser { tokens, pos: 0 };
        let value = parser.expr()?;
        if parser.pos != parser.tokens.len() {
            return Err(format!("unexpected token at position {}", parser.pos));
        }
        Ok(value)
    }

    #[derive(Debug, Clone, PartialEq)]
    enum Token {
        Num(f64),
        Op(char),
        LParen,
        RParen,
    }

    fn tokenize(input: &str) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();
        let chars: Vec<char> = input.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            match c {
                ' ' | '\t' => i += 1,
                '0'..='9' | '.' => {
                    let start = i;
                    while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                        i += 1;
                    }
                    let text: String = chars[start..i].iter().collect();
                    let n = text
                        .parse::<f64>()
                        .map_err(|_| format!("bad number: {text}"))?;
                    tokens.push(Token::Num(n));
                }
                '+' | '-' | '*' | '/' => {
                    tokens.push(Token::Op(c));
                    i += 1;
                }
                '(' => {
                    tokens.push(Token::LParen);
                    i += 1;
                }
                ')' => {
                    tokens.push(Token::RParen);
                    i += 1;
                }
                other => return Err(format!("unexpected character: {other}")),
            }
        }
        Ok(tokens)
    }

    struct Parser {
        tokens: Vec<Token>,
        pos: usize,
    }

    impl Parser {
        fn peek(&self) -> Option<&Token> {
            self.tokens.get(self.pos)
        }

        // expr := term (('+' | '-') term)*
        fn expr(&mut self) -> Result<f64, String> {
            let mut value = self.term()?;
            while let Some(Token::Op(op @ ('+' | '-'))) = self.peek().cloned() {
                self.pos += 1;
                let rhs = self.term()?;
                value = if op == '+' { value + rhs } else { value - rhs };
            }
            Ok(value)
        }

        // term := factor (('*' | '/') factor)*
        fn term(&mut self) -> Result<f64, String> {
            let mut value = self.factor()?;
            while let Some(Token::Op(op @ ('*' | '/'))) = self.peek().cloned() {
                self.pos += 1;
                let rhs = self.factor()?;
                if op == '*' {
                    value *= rhs;
                } else {
                    if rhs == 0.0 {
                        return Err("division by zero".into());
                    }
                    value /= rhs;
                }
            }
            Ok(value)
        }

        // factor := number | '-' factor | '(' expr ')'
        fn factor(&mut self) -> Result<f64, String> {
            match self.peek().cloned() {
                Some(Token::Num(n)) => {
                    self.pos += 1;
                    Ok(n)
                }
                Some(Token::Op('-')) => {
                    self.pos += 1;
                    Ok(-self.factor()?)
                }
                Some(Token::LParen) => {
                    self.pos += 1;
                    let value = self.expr()?;
                    if self.peek() != Some(&Token::RParen) {
                        return Err("missing closing parenthesis".into());
                    }
                    self.pos += 1;
                    Ok(value)
                }
                Some(t) => Err(format!("unexpected token: {t:?}")),
                None => Err("unexpected end of expression".into()),
            }
        }
    }
}

fn main() {
    let question = "What is (2 + 3) * 4 - 6 / 3?";
    match run_agent(&mut RuleModel, question, 8) {
        Ok((answer, history)) => {
            for msg in &history {
                println!("{msg:?}");
            }
            println!("Day 85 AI Agent Answer: {answer}");
        }
        Err(e) => eprintln!("agent failed: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays back a fixed list of steps, whatever the history says.
    struct Scripted(Vec<AgentStep>);

    impl Model for Scripted {
        fn next_step(&mut self, _history: &[Message]) -> AgentStep {
            if self.0.is_empty() {
                AgentStep::Final("out of script".into())
            } else {
                self.0.remove(0)
            }
        }
    }

    #[test]
    fn calculator_handles_precedence_parens_and_unary_minus() {
        assert_eq!(calculator::evaluate("2 + 3 * 4"), Ok(14.0));
        assert_eq!(calculator::evaluate("(2 + 3) * 4"), Ok(20.0));
        assert_eq!(calculator::evaluate("10 / 4"), Ok(2.5));
        assert_eq!(calculator::evaluate("-3 + 5"), Ok(2.0));
        assert_eq!(calculator::evaluate("2 * -(1 + 1)"), Ok(-4.0));
        assert_eq!(calculator::evaluate("17 - 4 - 3"), Ok(10.0));
    }

    #[test]
    fn calculator_rejects_bad_input() {
        assert!(calculator::evaluate("1 / 0").is_err());
        assert!(calculator::evaluate("(1 + 2").is_err());
        assert!(calculator::evaluate("2 +").is_err());
        assert!(calculator::evaluate("rm -rf").is_err());
        assert!(calculator::evaluate("").is_err());
    }

    #[test]
    fn answer_comes_from_the_tool_result() {
        let (answer, history) = run_agent(&mut RuleModel, "What is 6 * 7?", 8).unwrap();
        assert_eq!(answer, "The answer is 42.");
        assert!(history.contains(&Message::ToolResult {
            name: "calculator".into(),
            output: "42".into()
        }));
    }

    #[test]
    fn tool_error_goes_back_to_the_model() {
        let (answer, _) = run_agent(&mut RuleModel, "What is 1 / 0?", 8).unwrap();
        assert_eq!(answer, "I could not work that out: division by zero.");
    }

    #[test]
    fn unknown_tool_is_rejected_before_it_runs() {
        let mut model = Scripted(vec![AgentStep::ToolCall {
            name: "drop_db".into(),
            arg: "prod".into(),
        }]);
        let out = run_agent(&mut model, "clean up", 8);
        assert_eq!(out, Err(AgentError::UnknownTool("drop_db".into())));
    }

    #[test]
    fn step_budget_stops_a_looping_model() {
        let calls = vec![
            AgentStep::ToolCall {
                name: "calculator".into(),
                arg: "1 + 1".into()
            };
            10
        ];
        let out = run_agent(&mut Scripted(calls), "loop", 3);
        assert_eq!(out, Err(AgentError::MaxStepsExceeded(3)));
    }

    #[test]
    fn extracts_expression_from_question() {
        assert_eq!(
            extract_expression("What is (2 + 3) * 4?"),
            Some("(2 + 3) * 4".into())
        );
        assert_eq!(extract_expression("Hello there"), None);
    }
}
