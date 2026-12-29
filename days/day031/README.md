# Day 031: HashSet<T>

**Goal:** track unique values and compare groups of them.

## Theory
- `HashSet<T>` stores unique values. `insert` returns `false` if the value was already there, which makes duplicate checks a one-liner.
- Membership: `contains(&x)`, fast regardless of size.
- Set operations return iterators: `union`, `intersection`, `difference`, `symmetric_difference`.
- They answer change questions directly: rules added (`new - old`), removed (`old - new`), unchanged (`old ∩ new`).
- `BTreeSet` keeps values sorted; use it when you print or compare ordered output.
- Build from a list: `let s: HashSet<_> = list.iter().copied().collect();` or `HashSet::from([1, 2])`.

## Code in `main.rs`
- `diff_rules(before, after)` returns added rules, removed rules and how many stayed.
- `first_duplicate` finds the first repeated IP using `insert`'s return value.

## Exercise
Write `common_ports(&[Vec<u16>]) -> Vec<u16>`: the ports open on every host, sorted. Start from the first host's set and intersect with each of the rest.

## Run it
```bash
cd days/day031
rustc --edition 2021 --test main.rs -o /tmp/day031_test && /tmp/day031_test
rustc --edition 2021 main.rs -o /tmp/day031 && /tmp/day031
```
