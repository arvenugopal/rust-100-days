# Day 038: Lifetimes in Structs

**Goal:** hold borrowed data in a struct for zero-copy parsing.

## Theory
- A struct that stores a reference needs a lifetime parameter: `struct LogEntry<'a> { level: &'a str, .. }`.
- It reads as "a LogEntry can't outlive the text it points into".
- Methods go in `impl<'a> LogEntry<'a> { .. }`.
- This is how fast parsers work: fields point into the original buffer instead of allocating new `String`s.
- If a struct must outlive its source, store owned `String`s instead and accept the copy.
- A cursor type like `Tokens<'a>` can hand out `&'a str` slices that stay valid after the cursor itself is gone.

## Code in `main.rs`
- `LogEntry::parse(line)` splits a log line into borrowed `time`, `level` and `message`.
- `Tokens` is a cursor that returns whitespace-separated tokens from its input.
- The commented block in `main` shows error E0597 when the text is dropped too early.

## Exercise
Write `error_messages(log) -> Vec<&str>` that parses every line and returns only the error messages, still borrowed from `log`.

Hint: `filter_map(LogEntry::parse)` then `filter(LogEntry::is_error)`.

## Run it
```bash
cd days/day038
rustc --edition 2021 --test main.rs -o /tmp/day038_test && /tmp/day038_test
rustc --edition 2021 main.rs -o /tmp/day038 && /tmp/day038
```
