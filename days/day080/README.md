# Day 080: Audit Log Hashing

**Goal:** make a log that shows if anyone changed or deleted an entry, by chaining each entry's hash to the one before it.

## Theory
- An **audit log** records who did what and when, for example every tool an agent ran. It is only useful if you can trust it hasn't been edited afterwards.
- A **hash** turns any text into a fixed-size number; change one character and the hash changes completely.
- In a **hash chain**, each entry stores the hash of (previous entry's hash + this entry's content). Edit any entry and its hash no longer matches; delete one and the next entry's link breaks. Verifying the chain from the start finds the first bad entry.
- This lesson uses **FNV-1a**, a simple 64-bit hash that fits in a few lines. It is not secure against a deliberate attacker, who could forge matching hashes. Real audit logs use **SHA-256** (the `sha2` crate) and often sign the latest hash or store it somewhere separate, so the whole chain can't be rewritten.
- Keep entries in a fixed format (here, `|`-separated fields with escaping) so the same entry always produces the same text and the same hash.
- Store hashes as hex text so the log stays readable.

## Code in `main.rs`
- `fnv1a64` is the hash; `to_hex` prints it.
- `AuditLog::append` builds the line, links it to the previous hash, and stores it. `verify` walks the chain and returns the index of the first entry that doesn't match.
- `main` appends agent tool calls, verifies, then edits one entry and deletes another to show both being caught.

## Exercise
Add `AuditLog::export()` that writes one line per entry (`seq|time|actor|action|prev|hash`) and `AuditLog::import(text)` that reads it back and verifies it, returning an error naming the first bad line.

## Run it
```bash
cd days/day080
rustc --edition 2021 --test main.rs -o /tmp/day080_test && /tmp/day080_test
rustc --edition 2021 main.rs -o /tmp/day080 && /tmp/day080
```
