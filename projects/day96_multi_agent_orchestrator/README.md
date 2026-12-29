# Capstone 4: Multi-Agent Orchestrator

Planner, executor and reviewer as workflow states, with a human approval gate before anything runs.

`run_orchestrator(requires_approval, approved, review_ok)` returns:
- `NeedsApproval` when approval is required and not given,
- `Done` when the reviewer passes the result,
- `Failed` when the reviewer rejects it.

It sits at Day 96 (Human Approval Gate), after the planner, executor and reviewer days (93 to 95).

## Run
```bash
cargo test -p day96_multi_agent_orchestrator
cargo run -p day96_multi_agent_orchestrator
```
