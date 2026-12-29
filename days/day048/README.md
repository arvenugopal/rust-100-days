# Day 048: RefCell<T> Interior Mutability

**Goal:** change a value behind a shared reference with `RefCell<T>`, and combine it with `Rc`.

## Theory
- Rust's rule is many readers or one writer, checked at compile time. `RefCell<T>` moves that check to run time, so you can change a value even when you only hold `&` to the cell. This is called **interior mutability**.
- `cell.borrow()` gives a read guard, `cell.borrow_mut()` gives a write guard. The guard ends when it goes out of scope.
- Break the rule at run time (a `borrow_mut` while a `borrow` is alive) and the program panics. `try_borrow_mut` returns an error instead.
- `Rc<RefCell<T>>` is the common pair: several owners, and any of them can change the shared value.
- `Cell<T>` is the simpler version for `Copy` values: `get` and `set`, no guards, no panics.
- Keep borrows short. Take the guard, do the change, and let it drop.

## Code in `main.rs`
- `Inventory` is shared between two `Shelf` views through `Rc<RefCell<..>>`. Restocking through one shelf is seen by the other.
- `Counter` uses `Cell<u32>` to count calls from a method that only takes `&self`.
- `main` also shows `try_borrow_mut` failing while a read borrow is alive.

## Exercise
Add `Shelf::take(&self, item, n) -> Result<(), String>` that lowers the count, or returns an error when there aren't enough. Add a test that takes from one shelf and checks the other shelf sees the new count.

## Run it
```bash
cd days/day048
rustc --edition 2021 --test main.rs -o /tmp/day048_test && /tmp/day048_test
rustc --edition 2021 main.rs -o /tmp/day048 && /tmp/day048
```
