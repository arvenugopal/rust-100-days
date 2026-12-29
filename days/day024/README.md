# Day 024: Paths & use

**Goal:** name items by path and bring them into scope cleanly.

## Theory
- A **path** names an item: `std::collections::HashMap`, `crate::config::DEFAULT_PORT`, `super::helper`.
  - `crate::` starts at the root of this crate,
  - `super::` goes up one module,
  - `self::` is the current module.
- `use` brings a path into scope: `use std::collections::HashMap;`.
- Group imports: `use std::collections::{BTreeMap, HashMap};`. Rename: `use std::io::Result as IoResult;`.
- `use std::fmt::Write as _;` imports a trait only so its methods (`write!` on a String) work, without taking up the name.
- `pub use` **re-exports**: callers can write `config::port` even though it lives in `config::parse`.
- Convention: import types by name (`HashMap`), but call functions through their module (`fs::read_to_string`), so readers see where they come from.

## Code in `main.rs`
- `config::parse::port` and `port_via_crate_path` reach the same constant two ways.
- `pub use parse::port;` re-exports a function one level up.
- `services_by_team` uses `BTreeMap` for sorted output.
- `render` uses `writeln!` into a `String`, which needs the `fmt::Write` trait in scope.

## Exercise
Write `render(settings: &HashMap<&str, String>) -> String` that returns sorted `key=value` lines. Remove the `use std::fmt::Write as _;` line and read the compiler's suggestion.

## Run it
```bash
cd days/day024
rustc --edition 2021 --test main.rs -o /tmp/day024_test && /tmp/day024_test
rustc --edition 2021 main.rs -o /tmp/day024 && /tmp/day024
```
