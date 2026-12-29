# Day 042: fold & collect

**Goal:** boil a list down to one value with `fold`, and build any collection with `collect`.

## Theory
- `fold(start, |acc, item| ...)` carries an accumulator through the list and returns it at the end. `sum`, `count`, `max` and `min` are ready-made folds.
- `collect()` builds whatever type you ask for: `Vec`, `String`, `HashMap`, `HashSet`, `BTreeMap`. Name the type on the `let` or with the turbofish `collect::<Vec<_>>()`.
- Collecting pairs `(key, value)` gives you a map in one line.
- Collecting `Result`s into `Result<Vec<T>, E>` stops at the first error and returns it. That is how you say "parse all of these, or tell me which one failed".
- `Option`s collect the same way: `Option<Vec<T>>` is `None` if any item was `None`.

## Code in `main.rs`
- `total_cents` folds order lines `(price, quantity)` into one total, and `longest_word` uses `fold` to find a maximum by hand.
- `word_lengths` collects into a `HashMap`, and `initials` collects `char`s into a `String`.
- `parse_all` collects into `Result<Vec<i32>, String>` and reports the first bad entry.
- `main` prints each result.

## Exercise
Write `summary(scores)` that returns `(count, total, highest)` in a single `fold` over the list. An empty list gives `(0, 0, None)`.

## Run it
```bash
cd days/day042
rustc --edition 2021 --test main.rs -o /tmp/day042_test && /tmp/day042_test
rustc --edition 2021 main.rs -o /tmp/day042 && /tmp/day042
```
