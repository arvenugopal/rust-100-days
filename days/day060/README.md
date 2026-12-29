# Day 060: Newtype Pattern

**Goal:** wrap a plain type in a newtype so the compiler stops you mixing up values that share a type, and so you can check values once.

## Theory
- A **newtype** is a tuple struct with one field: `struct UserId(u32);`. At run time it costs nothing; it is the same size as the `u32` inside.
- At compile time it is a different type. A function that takes `UserId` won't accept an `OrderId` or a bare `u32`, so arguments can't be swapped by mistake.
- Make the constructor check the value and keep the field private: `Email::parse(text) -> Result<Email, _>`. Every `Email` in the program is then known to be valid, and no other code needs to check again.
- Newtypes let you implement traits on types you don't own. You can't `impl Display for Vec<String>`, but you can for `struct Tags(Vec<String>)`.
- Units are a classic use: `Meters(f64)` and `Feet(f64)` can't be added by accident, and `From` converts between them.
- Implement only the operations that make sense: adding two `Money` values is fine, multiplying them isn't.
- `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]` brings the usual traits; `.0` reaches the inner value inside the module.

## Code in `main.rs`
- `UserId` and `OrderId` wrap `u32` and can't be mixed up in `find_order`.
- `Email::parse` lowercases and checks an address once; the inner `String` is private.
- `Money` wraps cents, implements `Add` and `Display` (`₹12.50`), and refuses negative amounts.
- `Tags` wraps `Vec<String>` so it can have its own `Display`.

## Exercise
Write `Meters(f64)` and `Feet(f64)` with `impl From<Feet> for Meters` (1 foot is 0.3048 m) and `Add` for `Meters`, then test that `Meters(1.0) + Feet(10.0).into()` is about 4.048.

## Run it
```bash
cd days/day060
rustc --edition 2021 --test main.rs -o /tmp/day060_test && /tmp/day060_test
rustc --edition 2021 main.rs -o /tmp/day060 && /tmp/day060
```
