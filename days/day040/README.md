# Day 040: Iterators & next()

**Goal:** build your own iterator and use the standard adapters on it.

## Theory
- An iterator implements one method: `fn next(&mut self) -> Option<Self::Item>`. `None` means finished.
- `for x in thing` calls `next()` until `None`.
- Implement `Iterator` and you get every adapter for free: `map`, `filter`, `take`, `skip`, `enumerate`, `zip`, `sum`, `count`, `collect`, and more.
- Iterators are **lazy**: building a chain does nothing until something consumes it.
- `type Item = [u8; 4];` declares what the iterator yields (an **associated type**).
- Watch the edges: here, stopping after the last address without overflowing past `255.255.255.255`.

## Code in `main.rs`
- `HostRange` yields every IPv4 address between two addresses, crossing octet boundaries.
- `main` filters out network and broadcast addresses, takes three, and collects them.
- `Backoff` is a second iterator for retry delays.

## Exercise
Write `Backoff::new(base, max)` as an iterator that yields `base, base*2, base*4, ..` and stops before going over `max`. Then use `.sum()` on it to get the total wait.

## Run it
```bash
cd days/day040
rustc --edition 2021 --test main.rs -o /tmp/day040_test && /tmp/day040_test
rustc --edition 2021 main.rs -o /tmp/day040 && /tmp/day040
```
