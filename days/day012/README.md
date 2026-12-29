# Day 012: Mutable Borrowing (&mut T)

**Goal:** change a value in place without taking ownership.

## Theory
- `&mut value` lends the value with permission to change it. The owner must itself be `mut`.
- **The rule:** at any moment you can have either one `&mut` or any number of `&`, never both. Two writers, or a writer and a reader, can't touch the same data at once. That's how Rust rules out data races at compile time.
- `*r` dereferences: `*counter += 1` changes the value behind the reference. Method calls (`v.push(x)`) dereference for you.
- `iter_mut()` gives a `&mut` to each element in turn.
- A borrow ends after its last use, not at the end of the block, so short borrows rarely clash.

## Code in `main.rs`
- `add_tag(&mut tags, "cli")` inserts only if missing and keeps the list sorted.
- `bump(&mut visits, 3)` changes a number through a reference.
- `normalise_all(&mut names)` trims and lowercases every name in place, then removes duplicates.

## Exercise
Write `normalise_all(names: &mut Vec<String>)` so `[" Asha ", "asha", "RAVI"]` becomes `["asha", "ravi"]`. Then uncomment the two `&mut names` lines in `main` and read error E0499.

Hint: `sort()` then `dedup()` removes duplicates that sit next to each other.

## Run it
```bash
cd days/day012
rustc --edition 2021 --test main.rs -o /tmp/day012_test && /tmp/day012_test
rustc --edition 2021 main.rs -o /tmp/day012 && /tmp/day012
```
