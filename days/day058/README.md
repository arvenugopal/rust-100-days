# Day 058: Builder Pattern

**Goal:** build objects with many optional settings using the builder pattern, and check them before they are created.

## Theory
- Rust has no default arguments and no named arguments. When a type has many optional settings, a constructor with eight parameters is hard to read and easy to get wrong.
- A **builder** is a second type that collects the settings one method at a time and then makes the real object with `build()`.
- Each setter takes `self` by value and returns `Self`, so calls chain: `Pizza::builder().size(Large).topping("olive").build()`.
- `build()` is the one place to check the settings and return `Result`. The finished object can then never be invalid.
- Required values can go in `builder(required)` itself, so they can't be forgotten.
- `#[derive(Default)]` on the builder gives every optional setting a starting value.
- You'll meet builders in the standard library (`thread::Builder`, `OpenOptions`, `Command`) and in most HTTP client crates.

## Code in `main.rs`
- `Email` is the finished type; its fields are private, so the only way to make one is through `EmailBuilder`.
- The builder sets recipients, cc, subject, body and a priority, and `build()` checks that there is at least one recipient, every address has an `@`, and the subject isn't empty.
- `Email::summary` shows the result.

## Exercise
Add an `attachment(name)` setter that can be called several times, and make `build()` reject more than 3 attachments. Add tests for both.

## Run it
```bash
cd days/day058
rustc --edition 2021 --test main.rs -o /tmp/day058_test && /tmp/day058_test
rustc --edition 2021 main.rs -o /tmp/day058 && /tmp/day058
```
