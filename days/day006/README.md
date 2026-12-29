# Day 006: Functions & Return Values

**Goal:** write functions that return values the Rust way.

## Theory
- Parameters always carry a type: `fn usable_hosts(prefix_len: u8) -> u64`. Rust never infers function signatures, so the signature is the contract.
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
- `usable_hosts(prefix)` counts usable IPv4 hosts, with an early `return` for bad input and the /31 and /32 special cases.
- `split_seconds` returns minutes and seconds as a tuple.
- `prefix_to_mask(24)` returns `"255.255.255.0"`.

## Exercise
Write `prefix_to_mask(prefix_len: u8) -> String`. Shift `u32::MAX` left by `32 - prefix_len`, then turn the `u32` into four octets.

Hint: `u32::to_be_bytes()` gives the octets in network order. Watch /0: shifting a `u32` by 32 is an overflow, so handle it first.

## Run it
```bash
cd days/day006
rustc --edition 2021 --test main.rs -o /tmp/day006_test && /tmp/day006_test
rustc --edition 2021 main.rs -o /tmp/day006 && /tmp/day006
```
