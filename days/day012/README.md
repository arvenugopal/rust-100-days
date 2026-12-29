# Day 012: Mutable Borrowing (&mut T)

**Goal:** change a value in place without taking ownership.

## Theory
- `&mut value` lends the value with permission to change it. The owner must itself be `mut`.
- **The rule:** at any moment you can have either one `&mut` or any number of `&`, never both. Two writers, or a writer and a reader, can't touch the same data at once. That's how Rust rules out data races at compile time.
- `*r` dereferences: `*counter += 1` changes the value behind the reference. Method calls (`v.push(x)`) dereference for you.
- `iter_mut()` gives a `&mut` to each element in turn.
- A borrow ends after its last use, not at the end of the block, so short borrows rarely clash.

## Code in `main.rs`
- `add_vlan(&mut vlans, 15)` inserts only if missing and keeps the list sorted.
- `bump(&mut drops, 3)` changes a number through a reference.
- `normalise_all(&mut hosts)` trims and lowercases every hostname in place, then removes duplicates.

## Exercise
Write `normalise_all(hosts: &mut Vec<String>)` so `[" Web-01 ", "web-01", "DB-01"]` becomes `["db-01", "web-01"]`. Then uncomment the two `&mut hosts` lines in `main` and read error E0499.

Hint: `sort()` then `dedup()` removes duplicates that sit next to each other.

## Run it
```bash
cd days/day012
rustc --edition 2021 --test main.rs -o /tmp/day012_test && /tmp/day012_test
rustc --edition 2021 main.rs -o /tmp/day012 && /tmp/day012
```
