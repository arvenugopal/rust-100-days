# Day 025: Result<T, E>

**Goal:** return errors as values that callers must handle.

## Theory
- `Result<T, E>` is `Ok(value)` or `Err(error)`. Use it for failures you expect: bad input, missing files, a refused request.
- `panic!` is for bugs, where the program reached a state that should be impossible.
- The error type `E` can be anything. An enum that lists each failure (`WrongShape`, `NotANumber`, `OutOfRange`) lets callers react to each one.
- Handle with `match`, or use combinators: `map`, `map_err`, `and_then`, `unwrap_or`, `ok()`.
- `is_ok()` / `is_err()` check without unpacking. `matches!(r, Err(DateError::OutOfRange(_)))` checks the variant in tests.
- Day 26 shortens all the `match`/`return Err` lines here with `?`.

## Code in `main.rs`
- `parse_date("2026-12-29")` returns `Ok((2026, 12, 29))` or one of three errors, written out longhand with `match`.
- `year_or_zero` uses `map` and `unwrap_or`.
- `partition_dates` sorts a list into the dates that parsed and messages for the rest.

## Exercise
Write `partition_dates(list) -> (good, bad)`, where `bad` holds messages like `x: WrongShape`. Then rewrite `parse_date` yourself after reading Day 26.

## Run it
```bash
cd days/day025
rustc --edition 2021 --test main.rs -o /tmp/day025_test && /tmp/day025_test
rustc --edition 2021 main.rs -o /tmp/day025 && /tmp/day025
```
