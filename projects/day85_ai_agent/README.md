# Capstone 1: Tool-Calling AI Agent

An agent loop where the model picks the next step from the conversation history, tools run, and their results go back into that history.

## How it works
- **`Model` trait:** `next_step(&history) -> AgentStep`. A real LLM client and the deterministic `RuleModel` used here implement the same trait, so tests never need a network call.
- **Tool registry:** only names in `TOOLS` run. Anything else (`drop_db`) is rejected before execution.
- **Calculator tool:** a recursive-descent parser for `+ - * /`, parentheses and unary minus, with a divide-by-zero check. No `eval`, no shelling out.
- **Tool results flow back:** success becomes `Message::ToolResult`, failure becomes `Message::ToolError`. The model reads either one and decides what to say.
- **Step budget:** `max_steps` stops a model that keeps calling tools.

## Run
```bash
cargo test -p day85_ai_agent
cargo run -p day85_ai_agent
```

## Next steps
Swap `RuleModel` for an HTTP client that sends the history to an LLM and parses a JSON tool call back. The loop, registry and budget stay the same.
