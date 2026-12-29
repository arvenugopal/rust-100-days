# Day 031: HashSet<T>

**Goal:** track unique values and compare groups of them.

## Theory
- `HashSet<T>` stores unique values. `insert` returns `false` if the value was already there, which makes duplicate checks a one-liner.
- Membership: `contains(&x)`, fast regardless of size.
- Set operations return iterators: `union`, `intersection`, `difference`, `symmetric_difference`.
- They answer change questions directly: who joined (`new - old`), who left (`old - new`), who stayed (`old ∩ new`).
- `BTreeSet` keeps values sorted; use it when you print or compare ordered output.
- Build from a list: `let s: HashSet<_> = list.iter().copied().collect();` or `HashSet::from([1, 2])`.

## Code in `main.rs`
- `diff_lists(before, after)` returns who joined, who left and how many stayed.
- `first_duplicate` finds the first repeated email using `insert`'s return value.

## Exercise
Write `common(&[Vec<u32>]) -> Vec<u32>`: the numbers that appear in every list, sorted. Start from the first list's set and intersect with each of the rest.

## Run it
```bash
cd days/day031
rustc --edition 2021 --test main.rs -o /tmp/day031_test && /tmp/day031_test
rustc --edition 2021 main.rs -o /tmp/day031 && /tmp/day031
```
