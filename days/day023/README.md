# Day 023: Modules & Visibility

**Goal:** split code into modules and decide what the outside world may touch.

## Theory
- `mod shop { ... }` creates a namespace. In a real project, `mod shop;` loads `src/shop.rs`.
- Items are **private by default**: visible inside their module and its children, nowhere else.
- `pub` makes an item visible to the parent. `pub(crate)` makes it visible across this crate but not to users of your library.
- A `pub struct` with private fields can only be built by functions in its own module. That's how you make invalid values impossible: here `Price` can only come from `Price::parse`.
- Child modules can see their ancestors' private items; parents can't see into private children.

## Code in `main.rs`
- `shop::Price` is public; its `cents` field is private, so `Price::parse("12.50")` is the only way in.
- `shop::helpers` is a private module that `Price::with_tax` uses.
- `shop::names::is_valid_word` is `pub(crate)`.
- The commented-out lines in `main` show the two errors you'd get reaching into private items.

## Exercise
Write `names::is_valid_code(code) -> bool`: a product code like `tea-green-500` is valid when it has at most 5 dash-separated words and every word is 1 to 20 lowercase letters or digits. `"a--b"` fails because of the empty word.

## Run it
```bash
cd days/day023
rustc --edition 2021 --test main.rs -o /tmp/day023_test && /tmp/day023_test
rustc --edition 2021 main.rs -o /tmp/day023 && /tmp/day023
```
