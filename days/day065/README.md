# Day 065: Structured Logging

**Goal:** write log lines as structured key/value events, filter them by level, and carry context such as a request id.

## Theory
- A plain log line like `"user 7 bought 3 items"` is easy to read but hard to search. A **structured** event keeps the values as fields: `msg="purchase" user_id=7 items=3`. Tools can then filter on `user_id=7` or add up `items`.
- Two common output formats: **logfmt** (`key=value` pairs on one line) and **JSON lines** (one JSON object per line). Both are machine-readable; JSON is what most log platforms take.
- **Levels** (Error, Warn, Info, Debug, Trace) let you choose how much to keep. Set a minimum level per environment: Debug while developing, Info in production.
- **Context** fields (a request id, a user id) should be added once and then appear on every line written while handling that request. In the `tracing` crate these are called spans.
- Never log secrets. Redact fields such as `password` or `token` in the logger itself, so no caller can forget.
- In real projects use `tracing` with `tracing-subscriber`, or `log` with `env_logger`. This lesson builds the core of what they do.

## Code in `main.rs`
- `Level` is ordered, so `level >= min` decides whether an event is kept.
- `Event` holds a level, a message and a list of fields; `to_logfmt` and `to_json` format it, quoting values that need it.
- `Logger` has a minimum level, a list of context fields added to every event, and a `Vec<String>` sink so tests can read what was written.
- `with_context` returns a child logger that adds fields such as `request_id`.

## Exercise
Make the logger redact the values of fields named `password`, `token` or `secret` (write `***` instead), and add a test that a logged password never appears in the output.

## Run it
```bash
cd days/day065
rustc --edition 2021 --test main.rs -o /tmp/day065_test && /tmp/day065_test
rustc --edition 2021 main.rs -o /tmp/day065 && /tmp/day065
```
