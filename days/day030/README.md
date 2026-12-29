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
- `count_levels` counts log lines per level with the entry API.
- `group_by_site` groups host names by their site prefix with `or_default()`.
- `main` builds a map with `HashMap::from([..])` and removes a key.

## Exercise
Write `arp_table(lines)` that builds an IP-to-MAC table from `"ip mac"` lines and returns the IPs whose MAC changed. Treat MACs case-insensitively, so `AA` then `aa` is not a change.

Hint: `insert` returns the previous value.

## Run it
```bash
cd days/day030
rustc --edition 2021 --test main.rs -o /tmp/day030_test && /tmp/day030_test
rustc --edition 2021 main.rs -o /tmp/day030 && /tmp/day030
```
