# Day 015: Structs & Fields

**Goal:** model a real thing with named fields.

## Theory
- `struct User { name: String, email: String, age: u32, active: bool }` groups fields under one type. The struct owns its fields.
- **Field init shorthand:** if a variable has the field's name, write `User { name, email, .. }`.
- **Struct update syntax:** `User { email, ..base.clone() }` copies the remaining fields from another value.
- To change a field, the binding (or reference) must be `mut`. Rust has no per-field mutability.
- `#[derive(Debug)]` gives you `{:?}` and pretty `{:#?}` printing. `Clone` and `PartialEq` add `.clone()` and `==`.
- Fields are private to the module unless marked `pub` (modules come on Day 23).

## Code in `main.rs`
- `User` has a name, email, age and an active flag.
- `new_user` builds one with field init shorthand.
- `with_email` makes a copy with a new email using update syntax.
- `deactivate(&mut users, &["Ravi"])` flips `active` on matching users.

## Exercise
Write `deactivate(users: &mut [User], names: &[&str]) -> usize` that returns how many users changed. Running it twice with the same names should return 0 the second time.

## Run it
```bash
cd days/day015
rustc --edition 2021 --test main.rs -o /tmp/day015_test && /tmp/day015_test
rustc --edition 2021 main.rs -o /tmp/day015 && /tmp/day015
```
