# Day 013: String Slices (&str)

**Goal:** work with text without copying it.

## Theory
- `String` owns growable UTF-8 text on the heap. `&str` is a borrowed view: a pointer plus a length. String literals like `"ping"` are `&'static str`.
- `&s[0..4]` slices by **byte** position. In UTF-8 a character can take 1 to 4 bytes, so a slice that cuts a character in half panics. Prefer `split`, `split_once`, `find`, `trim`, `lines` and `chars`.
- `s.len()` is bytes; `s.chars().count()` is characters. "Chennai" is 7 and 7; "வணக்கம்" is 21 bytes but 7 chars.
- A function returning `&str` from its `&str` input borrows from that input: no allocation, and the result can't outlive the input.
- Take `&str` parameters: a `&String` converts automatically, a literal works as is.

## Code in `main.rs`
- `first_word("show ip route")` returns `"show"` as a slice.
- `key_value(" mtu = 9000 ")` returns `Some(("mtu", "9000"))`. The `?` there returns `None` early if there's no `=`; it gets a full day on Day 26.

## Exercise
Write `email_domain(email: &str) -> Option<&str>`: `"noc@example.net"` gives `Some("example.net")`, and `"bad"` or `"bad@"` give `None`.

Hint: `rfind('@')` returns the byte index of the last `@`.

## Run it
```bash
cd days/day013
rustc --edition 2021 --test main.rs -o /tmp/day013_test && /tmp/day013_test
rustc --edition 2021 main.rs -o /tmp/day013 && /tmp/day013
```
