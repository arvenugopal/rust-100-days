# Day 044: Test Assertions & should_panic

**Goal:** use every kind of assertion, check that code panics when it should, and write tests that return `Result`.

## Theory
- `assert!(cond)` fails when `cond` is false. `assert_eq!(a, b)` and `assert_ne!(a, b)` print both values when they fail, so prefer them for comparisons.
- Every assert takes an optional message: `assert_eq!(total, 10, "total for cart {id}")`. Add one when the values alone won't tell you which case failed.
- `#[should_panic]` makes a test pass only if the code panics. Add `expected = "some text"` so it only passes for the panic you meant.
- A test can return `Result<(), E>`. Use `?` inside it, and an `Err` fails the test. This reads better than `unwrap()` on every line.
- `#[ignore]` skips a slow test by default. Run ignored tests with `--ignored` (or `cargo test -- --ignored`).
- Floats are rarely exactly equal: check `(a - b).abs() < 1e-9` instead of `assert_eq!`.
- `debug_assert!` checks only in debug builds; use it for costly internal checks.

## Code in `main.rs`
- `Percentage::new` panics when the value is over 100, and `Percentage::try_new` returns an error instead.
- `average` returns `None` for an empty list.
- The tests use `assert_eq!` with messages, `assert_ne!`, a float tolerance, `#[should_panic(expected = ...)]`, a test returning `Result`, and one `#[ignore]` test.

## Exercise
Write `divide(a, b)` that panics with the message `"divide by zero"` when `b` is 0. Add one `#[should_panic(expected = "divide by zero")]` test and one normal test.

## Run it
```bash
cd days/day044
rustc --edition 2021 --test main.rs -o /tmp/day044_test && /tmp/day044_test
rustc --edition 2021 main.rs -o /tmp/day044 && /tmp/day044
```
