# Day 041: map & filter

**Goal:** turn one list into another with `map`, and keep only what you want with `filter`.

## Theory
- `map(|x| ...)` changes every item. `filter(|x| ...)` keeps the items where the closure returns `true`.
- Both are **lazy**: they build a new iterator and do no work until `collect`, `sum`, `count` or a `for` loop pulls the values.
- `iter()` gives `&T`, so a `filter` closure sees `&&T`. Write `|&&x|` or `|x| **x > 3`, or call `.copied()` first to work with plain values.
- `filter_map` does both in one step: return `Some(new)` to keep, `None` to drop. It is the usual way to parse a list and skip bad entries.
- `map` and `filter` chain in any order. Filter first when it cuts work: there is no point formatting an item you will throw away.

## Code in `main.rs`
- `prices_with_tax` uses `map` to add 18% tax to every price, in cents so there are no rounding surprises.
- `in_stock` keeps only the products with a quantity above zero.
- `parse_numbers` uses `filter_map` to read a list of strings and skip anything that isn't a number.
- `main` chains `filter` and `map` to list the names of products under a price.

## Exercise
Write `cheap_names(products, max_cents)` that returns the names of the products that are in stock and cost at most `max_cents`, in the same order. The tests check it.

## Run it
```bash
cd days/day041
rustc --edition 2021 --test main.rs -o /tmp/day041_test && /tmp/day041_test
rustc --edition 2021 main.rs -o /tmp/day041 && /tmp/day041
```
