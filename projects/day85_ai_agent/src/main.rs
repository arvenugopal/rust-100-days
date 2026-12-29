#[derive(Debug, PartialEq)]
pub enum AgentStep {
    ToolCall { name: String, arg: String },
    Final(String),
}

pub fn run_tool(name: &str, arg: &str) -> Result<String, String> {
    match name {
        "calculator" => match arg.trim() {
            "2 + 3" => Ok("5".to_string()),
            "6 * 7" => Ok("42".to_string()),
            _ => Err(format!("unsupported expression: {arg}")),
        },
        _ => Err(format!("unknown tool: {name}")),
    }
}

pub fn run_agent(max_steps: usize, steps: Vec<AgentStep>) -> Result<String, String> {
    for (idx, step) in steps.into_iter().enumerate() {
        if idx >= max_steps {
            return Err("max steps exceeded".to_string());
        }
        match step {
            AgentStep::ToolCall { name, arg } => {
                let _res = run_tool(&name, &arg)?;
            }
            AgentStep::Final(ans) => return Ok(ans),
        }
    }
    Err("max steps exceeded".to_string())
}

fn main() {
    let ans = run_agent(
        8,
        vec![
            AgentStep::ToolCall {
                name: "calculator".into(),
                arg: "2 + 3".into(),
            },
            AgentStep::Final("5".into()),
        ],
    )
    .expect("agent should succeed");
    println!("Day 85 AI Agent Answer: {ans}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        let out = run_agent(
            8,
            vec![
                AgentStep::ToolCall {
                    name: "calculator".into(),
                    arg: "6 * 7".into(),
                },
                AgentStep::Final("42".into()),
            ],
        );
        assert_eq!(out, Ok("42".to_string()));
    }

    #[test]
    fn unknown_tool_rejected() {
        let out = run_agent(
            8,
            vec![AgentStep::ToolCall {
                name: "drop_db".into(),
                arg: "prod".into(),
            }],
        );
        assert!(out.is_err());
    }
}
