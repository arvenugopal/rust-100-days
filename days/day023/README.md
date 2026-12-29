# Day 023: Modules & Visibility

**Goal:** split code into modules and decide what the outside world may touch.

## Theory
- `mod net { ... }` creates a namespace. In a real project, `mod net;` loads `src/net.rs`.
- Items are **private by default**: visible inside their module and its children, nowhere else.
- `pub` makes an item visible to the parent. `pub(crate)` makes it visible across this crate but not to users of your library.
- A `pub struct` with private fields can only be built by functions in its own module. That's how you make invalid values impossible: here `Ipv4` can only come from `Ipv4::parse`.
- Child modules can see their ancestors' private items; parents can't see into private children.

## Code in `main.rs`
- `net::Ipv4` is public; its `octets` field is private, so `Ipv4::parse` is the only way in.
- `net::helpers` is a private module that `Ipv4::is_private` uses.
- `net::dns::is_valid_label` is `pub(crate)`.
- The commented-out lines in `main` show the two errors you'd get reaching into private items.

## Exercise
Write `dns::is_valid_hostname(name) -> bool`: at most 253 characters, and every dot-separated label valid (1 to 63 characters, letters, digits and `-`, not starting or ending with `-`). `"a..b"` fails because of the empty label.

## Run it
```bash
cd days/day023
rustc --edition 2021 --test main.rs -o /tmp/day023_test && /tmp/day023_test
rustc --edition 2021 main.rs -o /tmp/day023 && /tmp/day023
```
