# Day 019: Enums & Variants

**Goal:** model "one of these" with a type, not with strings or flags.

## Theory
- `enum Protocol { Tcp, Udp, Icmp }`: a value is exactly one variant.
- Variants can carry data in three shapes:
  - none: `Heartbeat`,
  - tuple style: `Latency(u32)`,
  - named fields: `LinkDown { iface: String, reason: String }`.
- Enums get `impl` blocks and methods like structs.
- **`Option<T>`** is a standard enum, `Some(T)` or `None`. Rust has no null, so "might be missing" is always visible in the type.
- Handling a variant usually means `match` (Day 20), which also pulls the data out.

## Code in `main.rs`
- `Protocol::number` returns the IP protocol number (TCP 6, UDP 17, ICMP 1).
- `Event::summary` formats each kind of event.
- `parse_command` turns CLI text into a `Command` enum, with `Unknown` for anything else.
- `default_port` returns `Option<u16>`.

## Exercise
Write `parse_command(line: &str) -> Command` for `ping <host>`, `show <what>` and `reload`. Anything else becomes `Command::Unknown(line)`. Parsing into an enum early means the rest of the program never handles raw strings.

## Run it
```bash
cd days/day019
rustc --edition 2021 --test main.rs -o /tmp/day019_test && /tmp/day019_test
rustc --edition 2021 main.rs -o /tmp/day019 && /tmp/day019
```
