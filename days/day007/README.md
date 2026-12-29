# Day 007: If/Else Expressions

**Goal:** use `if` as a value, not only as a branch.

## Theory
- Conditions must be `bool`. `if count { .. }` with an integer doesn't compile; write `if count > 0`.
- `if` is an **expression**, so it can sit on the right of `let`. Both branches then need the same type:
  ```rust
  let action = if rate > limit { "page on-call" } else { "log only" };
  ```
- `else if` chains are checked top to bottom, and the first true branch wins. Put the narrowest condition first.
- Ranges read well in conditions: `(200..300).contains(&status)` means 200 up to 299.
- Long chains over one value usually read better as `match` (Day 20).

## Code in `main.rs`
- `latency_label` sorts an RTT into good, fair or poor.
- `alert_action` picks an action with `if` as a value.
- `http_class` classifies a status code with ranges.

## Exercise
Write `http_class(status: u16) -> &'static str` returning success, redirect, client error, server error or unknown. Test the edges: 299, 300, 499, 500.

## Run it
```bash
cd days/day007
rustc --edition 2021 --test main.rs -o /tmp/day007_test && /tmp/day007_test
rustc --edition 2021 main.rs -o /tmp/day007 && /tmp/day007
```
