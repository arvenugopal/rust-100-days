# Day 030: HashMap<K, V>

**Goal:** look up values by key and count things.

## Theory
- `HashMap<K, V>` stores values by key. Keys need `Eq + Hash` (strings, numbers, tuples of them, your own types with `#[derive(PartialEq, Eq, Hash)]`).
- Insert: `insert(k, v)` returns the old value as `Option`, which tells you whether something was replaced.
- Read: `get(&k)` returns `Option<&V>`; `m[&k]` panics if missing; `contains_key`.
- **Entry API**: `*m.entry(k).or_insert(0) += 1;` counts; `m.entry(k).or_default().push(x);` groups.
- Remove: `remove(&k)`. Iterate: `for (k, v) in &m`, `keys()`, `values()`.
- Iteration order is random. Sort the keys, or use `BTreeMap`, when output order matters.

## Code in `main.rs`
- `word_count` counts words with the entry API.
- `group_by_letter` groups names by their first letter with `or_default()`.
- `main` builds a map with `HashMap::from([..])` and removes a key.

## Exercise
Write `phone_book(lines)` that builds a name-to-number map from `"name number"` lines and returns the names whose number changed. The same number twice is not a change.

Hint: `insert` returns the previous value.

## Run it
```bash
cd days/day030
rustc --edition 2021 --test main.rs -o /tmp/day030_test && /tmp/day030_test
rustc --edition 2021 main.rs -o /tmp/day030 && /tmp/day030
```
