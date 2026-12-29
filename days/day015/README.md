# Day 015: Structs & Fields

**Goal:** model a real thing with named fields.

## Theory
- `struct Server { name: String, ip: [u8; 4], port: u16, healthy: bool }` groups fields under one type. The struct owns its fields.
- **Field init shorthand:** if a variable has the field's name, write `Server { name, port, .. }`.
- **Struct update syntax:** `Server { port: 8443, ..base.clone() }` copies the remaining fields from another value.
- To change a field, the binding (or reference) must be `mut`. Rust has no per-field mutability.
- `#[derive(Debug)]` gives you `{:?}` and pretty `{:#?}` printing. `Clone` and `PartialEq` add `.clone()` and `==`.
- Fields are private to the module unless marked `pub` (modules come on Day 23).

## Code in `main.rs`
- `new_server` builds a `Server` with field init shorthand.
- `on_new_port` makes a copy with a different port using update syntax.
- `mark_down(&mut fleet, &["db-01"])` flips `healthy` on matching servers.

## Exercise
Write `mark_down(servers: &mut [Server], down: &[&str]) -> usize` that returns how many servers changed. Running it twice with the same names should return 0 the second time.

## Run it
```bash
cd days/day015
rustc --edition 2021 --test main.rs -o /tmp/day015_test && /tmp/day015_test
rustc --edition 2021 main.rs -o /tmp/day015 && /tmp/day015
```
