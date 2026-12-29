# Day 006: Functions & Return Values

**Goal:** write functions that return values the Rust way.

## Theory
- Parameters always carry a type: `fn bill_total(price: f64, quantity: u32, discount_percent: f64) -> f64`. Rust never infers function signatures, so the signature is the contract.
- **Statements** end in `;` and produce nothing. **Expressions** produce a value. A block's last expression, with no `;`, is what the block returns.
- `return x;` leaves early, which is handy for guard checks at the top.
- Return several values with a tuple: `-> (u64, u64)`.
- A function with no `->` returns `()`, the unit type.

```rust
fn double(x: u32) -> u32 {
    x * 2      // no semicolon: this is the return value
}
```
Add a `;` after `x * 2` and the compiler tells you the function now returns `()`.

## Code in `main.rs`
- `bill_total` multiplies price by quantity and takes off a discount, with an early `return` when the quantity is 0.
- `split_seconds` returns minutes and seconds as a tuple.
- `to_fahrenheit(100.0)` returns `212.0`.

## Exercise
Write `to_fahrenheit(celsius: f64) -> f64`. Check 100 gives 212 and -40 gives -40. Then add a semicolon after the last line and read the error.

## Run it
```bash
cd days/day006
rustc --edition 2021 --test main.rs -o /tmp/day006_test && /tmp/day006_test
rustc --edition 2021 main.rs -o /tmp/day006 && /tmp/day006
```
