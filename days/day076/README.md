# Day 076: Agent Step Loop

**Goal:** run the agent loop: ask the model, call the tool it picks, feed the result back, and repeat until it answers.

## Theory
- An **agent** is a loop around a model: the model reads the conversation and either answers or asks for a tool; your code runs the tool and adds the result to the conversation; then the model goes again.
- The model never runs anything itself. Your code decides whether a requested tool exists, checks the arguments and runs it. That's where safety lives.
- Feed **errors** back too (`ERROR unknown tool divide`). A model that sees what went wrong can often recover by choosing another tool or answering differently.
- Keep a **transcript** of every step: what the model said, which tool ran with which arguments, and what came back. It is your debugging record and your audit trail.
- Always cap the number of steps. Day 77 adds more guards; here it is a simple limit so a confused model can't loop forever.
- The loop doesn't care which model it talks to, because it only uses the `Model` trait. The capstone agent in `projects/day85_ai_agent` is a bigger version of this loop.

## Code in `main.rs`
- The tools and the registry come from Day 74; `RuleModel`, `ScriptedModel` and `parse_action` from Day 75.
- `run_agent` keeps a transcript, records each `Step`, and returns the answer or an error when the step limit is reached.
- `main` runs three questions with `RuleModel` and one scripted run where the model first asks for a tool that doesn't exist.

## Exercise
Make an unparseable model output count as a step: add `ERROR could not understand: ...` to the transcript and let the model try again instead of stopping. Test it with a `ScriptedModel` whose first output is nonsense.

## Run it
```bash
cd days/day076
rustc --edition 2021 --test main.rs -o /tmp/day076_test && /tmp/day076_test
rustc --edition 2021 main.rs -o /tmp/day076 && /tmp/day076
```
