# Day 056: JSON Parsing Basics

**Goal:** parse JSON text into a Rust value with a small hand-written parser, and read fields out of it safely.

## Theory
- JSON has six kinds of value: null, true/false, numbers, strings, arrays `[...]` and objects `{...}`. A Rust `enum` with one variant per kind holds any of them.
- A **recursive-descent parser** has one function per kind. `parse_value` looks at the next character and calls the right one; arrays and objects call `parse_value` again for their items.
- Track your position in the input and skip whitespace between tokens. On bad input, return an error that says what was expected and where.
- Strings need escape handling: `\"`, `\\`, `\n`, `\t` and `\uXXXX`.
- Reading a parsed value is all `Option`: `v.get("user")?.get("age")?.as_f64()`. A missing field gives `None` instead of a crash.
- In real projects use the `serde_json` crate: `serde_json::from_str::<MyStruct>(text)` parses straight into your own struct. Writing a parser once makes it clear what that crate does and why bad JSON gives the errors it does.

## Code in `main.rs`
- `Json` is the value enum. Objects use a `BTreeMap` so keys come out in a stable order.
- `Parser` walks the bytes: `value`, `string`, `number`, `array`, `object`, plus `literal` for `true`, `false` and `null`.
- `parse(text)` checks that nothing is left over after the value.
- `get`, `index`, `as_str` and `as_f64` read data out without panicking.

## Exercise
Add `Json::as_bool` and `Json::as_array`, then write `adult_names(text)` that parses a list of people like `[{"name":"Asha","age":31}]` and returns the names of everyone aged 18 or over.

## Run it
```bash
cd days/day056
rustc --edition 2021 --test main.rs -o /tmp/day056_test && /tmp/day056_test
rustc --edition 2021 main.rs -o /tmp/day056 && /tmp/day056
```
