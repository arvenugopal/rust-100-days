# Day 029: Strings (String vs &str)

**Goal:** build, clean and inspect text correctly.

## Theory
- `String` owns growable UTF-8 text. `&str` borrows text. Take `&str` parameters, return `String` when you make new text.
- Build: `String::new()`, `String::with_capacity(n)`, `push(char)`, `push_str(&str)`, `+=`, `format!`. `a + &b` moves `a` and borrows `b`.
- Inspect: `len()` (bytes), `chars().count()` (characters), `contains`, `starts_with`, `find`, `split`, `split_whitespace`, `lines`.
- Change: `trim`, `to_lowercase`, `to_uppercase`, `replace`, `repeat`.
- No `s[0]`: one character can be several bytes. Use `chars()`, `char_indices()` or methods that find boundaries for you.
- Collect characters back into a String: `.chars().map(..).collect::<String>()`.

## Code in `main.rs`
- `log_line` builds a syslog-style line with `push`, `push_str` and `+=`.
- `mask` hides all but the last 4 characters, counting characters, not bytes.
- `slug` turns a name into `kebab-case`.

## Exercise
Write `word_counts(text) -> Vec<(String, usize)>`: lowercase, split on anything that isn't a letter or digit, count, then sort by count (highest first) and word.

## Run it
```bash
cd days/day029
rustc --edition 2021 --test main.rs -o /tmp/day029_test && /tmp/day029_test
rustc --edition 2021 main.rs -o /tmp/day029 && /tmp/day029
```
