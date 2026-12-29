# Day 094: Executor Agent

**Goal:** run a plan step by step in dependency order, pass results between steps, and skip only the steps that depended on a failure.

## Theory
- The **executor** takes a checked plan (Day 93) and runs each step's action in order.
- Actions are looked up by name in a table of handlers, like the tool registry (Day 74). An unknown action is a failed step, not a crash.
- Each handler gets a **context**: the results of earlier steps. "Send invitations" needs the hall's address from "book the hall".
- When a step fails, every step that depends on it, directly or through others, is **skipped**. Steps that don't depend on it still run, so one failure doesn't throw away unrelated work.
- Record a status for every step (Done, Failed, Skipped) with the output or the error. That record is what a reviewer (Day 95), a person, or a retry looks at.
- Some failures are temporary (Day 70). Marking a step as retryable lets the executor try it again before giving up.

## Code in `main.rs`
- The plan helpers (`Step`, `step`, `order`) are copied from Day 93.
- `Handler` is a boxed function from the context to `Result<String, String>`.
- `execute` runs the steps in order, skips those whose dependencies didn't finish, and returns a `Report`.
- In `main`, the cake shop is closed, so ordering the cake fails while the hall and invitations still go ahead.

## Exercise
Add a `retries` setting: a step may be tried up to `retries + 1` times, and the report records how many attempts it took. Test it with a handler that fails once and then succeeds.

## Run it
```bash
cd days/day094
rustc --edition 2021 --test main.rs -o /tmp/day094_test && /tmp/day094_test
rustc --edition 2021 main.rs -o /tmp/day094 && /tmp/day094
```
