# Day 029b (bonus): Unicode: Bytes, Chars and What People See

**Goal:** handle text in any language without cutting a letter in half. Day 13 and Day 29 said "a `String` is UTF-8"; this lesson shows what that means when you count, slice and reverse text.

## Words to know
- **Unicode:** one big numbered list of every character in every script: `A` is U+0041, `é` is U+00E9, `த` (Tamil letter ta) is U+0BA4, `😀` is U+1F600.
- **UTF-8:** the way Rust stores those numbers as bytes. English letters take 1 byte, accented Latin letters 2, most Indian scripts 3, emoji 4.
- **`char`:** one Unicode number (a "scalar value"), always 4 bytes inside a Rust `char`.
- **Grapheme:** what a reader sees as one letter. It can be several `char`s: `e` + a combining accent, or a Tamil consonant + a vowel sign.

## Theory
A Rust `String` is a `Vec<u8>` that is guaranteed to hold valid UTF-8. Three ways to look at the same text:

| Text | `.len()` (bytes) | `.chars().count()` | Graphemes (what you see) |
|---|---|---|---|
| `"cat"` | 3 | 3 | 3 |
| `"café"` | 5 | 4 | 4 |
| `"தமிழ்"` (Tamil) | 15 | 5 | 3 |
| `"😀"` | 4 | 1 | 1 |

- **`.len()` counts bytes, not letters.** Use it for memory and file sizes, not for "how many characters".
- **You can't index a string with `s[0]`.** The compiler stops you, because byte 0 might be half of a character.
- **Slicing uses byte positions** and panics if a position is inside a character: `&"café"[0..4]` panics because `é` spans bytes 3 and 4. Use `is_char_boundary(i)`, `char_indices()`, or `get(a..b)`, which returns `None` instead of panicking.
- **`chars()`** walks the text one `char` at a time; `char_indices()` also gives each char's byte position; `bytes()` gives raw bytes.
- **Graphemes aren't in the standard library.** Real projects use the `unicode-segmentation` crate. With std only you can handle the common case of *combining marks* (accents and vowel signs that attach to the previous letter) by checking their Unicode ranges, as `main.rs` does for a few scripts.
- **Case changes can change length:** `"ß".to_uppercase()` is `"SS"`. `to_lowercase` and `to_uppercase` return a new `String` for this reason.
- **Reading bytes from outside** (a file, the network): `String::from_utf8(bytes)` returns an error for invalid UTF-8; `String::from_utf8_lossy` replaces bad bytes with `�`.

## Code in `main.rs`
- `describe(text)` returns bytes, chars and (approximate) graphemes.
- `truncate_chars(text, n)` keeps the first `n` characters without ever splitting one.
- `safe_slice(text, start, end)` returns `None` instead of panicking on a bad byte range.
- `reverse_graphemes(text)` reverses text while keeping each letter together with its accent or vowel sign.

## Exercise
Write `truncate_chars(text: &str, n: usize) -> &str` that returns the first `n` characters. Hint: `char_indices().nth(n)` gives the byte position where character `n` starts; if there is none, return the whole text. Check it with `"café au lait"` and with a Tamil word.

## Run it
```bash
cd days/day029b
rustc --edition 2021 --test main.rs -o /tmp/day029b_test && /tmp/day029b_test
rustc --edition 2021 main.rs -o /tmp/day029b && /tmp/day029b
```
