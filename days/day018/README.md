# Day 018: Associated Functions

**Goal:** build constructors and type-level helpers.

## Theory
- A function in an `impl` block with no `self` parameter is an **associated function**, called with `::`, as in `Timeout::from_secs(5)` or `String::new()`.
- Rust has no constructor keyword. `new` is a convention; named constructors (`from_secs`, `aggressive`) read better when there's more than one way to build a value.
- `Self` inside an `impl` means the type being implemented.
- **Associated constants:** `pub const DEFAULT: Timeout = ...;`, used as `Timeout::DEFAULT`.
- Private fields plus public constructors keep a type valid: callers can't build a `Timeout` that skips your rules.

## Code in `main.rs`
- `Timeout` has a private `millis` field, `from_millis`, `from_secs`, `from_mins` and a `DEFAULT` constant.
- `HealthCheck::new` sets defaults; `HealthCheck::aggressive` reuses `new` and overrides two fields with struct update syntax.

## Exercise
Write `Timeout::from_secs` and `Timeout::from_mins` on top of `from_millis`, so `Timeout::from_mins(1) == Timeout::from_secs(60)`.

## Run it
```bash
cd days/day018
rustc --edition 2021 --test main.rs -o /tmp/day018_test && /tmp/day018_test
rustc --edition 2021 main.rs -o /tmp/day018 && /tmp/day018
```
