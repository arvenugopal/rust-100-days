# Day 021: Option<T> & Some/None

**Goal:** handle a value that might not be there, without null.

## Theory
- `Option<T>` is an enum: `Some(value)` or `None`. Rust has no null, so a missing value is always visible in the type.
- You can't use an `Option<u16>` as a `u16` by accident; you have to say what happens when it's `None`.
- Ways to get the value out:
  - `match` / `if let`: handle both cases yourself,
  - `unwrap_or(default)`, `unwrap_or_default()`, `unwrap_or_else(|| ..)`: fallbacks,
  - `?`: return `None` from the current function early,
  - `unwrap()` / `expect("why")`: panic if `None`. Fine in tests, risky in services.
- Transform without unpacking: `map`, `and_then`, `filter`, `ok_or` (to `Result`).
- `.ok()` turns a `Result` into an `Option`, dropping the error. `filter_map` keeps only the `Some` values from an iterator.

## Code in `main.rs`
- `mgmt_ip(&inventory, host)` returns `Option<&str>` from a HashMap lookup.
- `parse_vlan("vlan 100")` uses `?` on Option twice and checks the range 1 to 4094.
- `port_or_default` chains `and_then`, `filter` and `unwrap_or`.

## Exercise
Write `first_and_count(config) -> (Option<u16>, usize)`: the first valid VLAN in a config, and how many lines were valid VLANs.

Hint: `config.lines().filter_map(parse_vlan)` gives you only the valid ones.

## Run it
```bash
cd days/day021
rustc --edition 2021 --test main.rs -o /tmp/day021_test && /tmp/day021_test
rustc --edition 2021 main.rs -o /tmp/day021 && /tmp/day021
```
