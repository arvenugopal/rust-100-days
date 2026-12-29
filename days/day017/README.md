# Day 017: Methods & impl Blocks

**Goal:** attach behaviour to a struct.

## Theory
- Methods go in `impl Account { ... }`. The first parameter says how the method uses the value:
  - `&self`: reads it (most methods),
  - `&mut self`: changes it,
  - `self`: takes ownership and consumes it (common for `into_*` conversions).
- Call with a dot: `acc.is_overdrawn()`. Rust adds the `&` or `&mut` for you.
- Inside a method, fields are `self.owner`, `self.balance`.
- After calling a `self` method, the value has moved, and using it again is a compile error.
- One type can have several `impl` blocks.

## Code in `main.rs`
- `Account::is_overdrawn` and `can_withdraw` read the account.
- `deposit` and `withdraw` change it.
- `close` consumes it and returns a closing statement.
- The balance is an `i64` in the smallest currency unit, which avoids float rounding with money.

## Exercise
Write `can_withdraw(&self, amount: i64, min_balance: i64) -> bool`: would the balance stay at or above `min_balance` after taking `amount` out? Reject zero and negative amounts.

## Run it
```bash
cd days/day017
rustc --edition 2021 --test main.rs -o /tmp/day017_test && /tmp/day017_test
rustc --edition 2021 main.rs -o /tmp/day017 && /tmp/day017
```
