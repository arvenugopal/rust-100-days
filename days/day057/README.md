# Day 057: JSON Serialization

**Goal:** turn Rust values into JSON text, with correct escaping, compact and pretty output, and a trait for your own types.

## Theory
- Serializing is the reverse of parsing: walk the value and write text. Each kind of value has one rule, and arrays and objects call the writer again for their items.
- Strings must be **escaped**: `"` becomes `\"`, `\` becomes `\\`, newline becomes `\n`, and other control characters become `\u00XX`. Skipping this is how broken JSON and injection bugs happen.
- Numbers: write whole numbers without `.0`. JSON has no NaN or infinity, so write `null` for them (that's what most libraries do).
- Pretty output adds newlines and indentation; compact output has no spaces. Both parse to the same value.
- A trait such as `ToJson` lets each of your structs say how it becomes JSON, and generic code can then serialize any of them.
- With the `serde` crate, `#[derive(Serialize)]` writes that trait for you and `serde_json::to_string_pretty` does the rest. A hand-written version shows what the derive generates.
- Test serializers with a **round trip**: serialize, parse back, and check you got the same value.

## Code in `main.rs`
- `Json` is the same value enum as Day 56.
- `to_compact` and `to_pretty` write it out, both using `escape` for strings.
- `ToJson` is implemented for `User` and `Order` (which contains a list of items), and for `Vec<T>` of anything that is `ToJson`.
- A small `parse` copied from Day 56's ideas (numbers, strings, arrays, objects) is used in the round-trip test.

## Exercise
Implement `ToJson` for `Option<T>` so that `None` becomes `null`, give `User` an optional `email: Option<String>` field, and add a test for both cases.

## Run it
```bash
cd days/day057
rustc --edition 2021 --test main.rs -o /tmp/day057_test && /tmp/day057_test
rustc --edition 2021 main.rs -o /tmp/day057 && /tmp/day057
```
