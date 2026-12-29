# Day 075: Deterministic Mock LLM

**Goal:** build a deterministic stand-in for an AI model, so agent code can be tested quickly, for free and with the same result every run.

## Theory
- Real model calls are slow, cost money, need a network and a key, and can answer differently each time. None of that belongs in unit tests.
- Put the model behind a **trait** (`Model`). Real code uses a client that calls an API; tests use a **mock** that implements the same trait.
- Two useful mocks: a **rule-based** one that answers from simple patterns, and a **scripted** one that replays a fixed list of outputs, so you can test an exact path, including odd ones such as a call to a tool that doesn't exist.
- Fix the **format** of what the model returns, and parse it into a typed `Action` (answer, or call a tool). Anything that doesn't parse is an error the agent must handle, not a crash.
- Deterministic tests catch regressions in your own code. You still need a small set of evaluation runs against the real model (Day 98) to check its behaviour.

## Code in `main.rs`
- `Action` is the parsed output: `Answer(text)` or `Call { tool, args }`. `parse_action` reads `CALL name k=v ...` and `ANSWER text`; underscores in values stand for spaces.
- `RuleModel` looks at the question and the last tool result and decides what to do.
- `ScriptedModel` returns its outputs in order and counts calls.

## Exercise
Teach `RuleModel` subtraction: `"what is 10 minus 4"` should produce `CALL subtract a=10 b=4`. Add a test for the output and for `parse_action` on it.

## Run it
```bash
cd days/day075
rustc --edition 2021 --test main.rs -o /tmp/day075_test && /tmp/day075_test
rustc --edition 2021 main.rs -o /tmp/day075 && /tmp/day075
```
