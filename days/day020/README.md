# Day 020: Match & Exhaustiveness

**Goal:** branch on shape and value, and let the compiler check you covered every case.

## Theory
- `match value { pattern => result, ... }` tries arms top to bottom and runs the first that fits. It's an expression, so it returns a value.
- **Exhaustive:** every possible value must be covered. Add a variant to an enum and every `match` that misses it stops compiling. That's the main reason to prefer enums over strings.
- Patterns: literals (`0`), alternatives (`22 | 23`), ranges (`1..=1023`), bindings (`p @ 1..=1023`), tuples (`(Idle, Start)`), wildcard (`_`).
- **Guards** add a condition: `c if c >= 95 => ...`.
- Matching on a tuple of `(state, event)` is a clean way to write a state machine.
- `if let Pattern = value { }` is a short form when only one arm matters.

## Code in `main.rs`
- `next_state` is a simplified BGP session state machine (Idle, Connect, OpenSent, Established).
- `port_class` uses literals, `|`, ranges and `@`.
- `cpu_alert` uses match guards.

## Exercise
Write `next_state(state: BgpState, event: BgpEvent) -> BgpState`: Start moves Idle to Connect, TcpConnected moves Connect to OpenSent, OpenReceived moves OpenSent to Established, any Error goes back to Idle, and anything else leaves the state as it was. Then add a variant `OpenConfirm` to `BgpState` and see what the compiler says about your matches.

## Run it
```bash
cd days/day020
rustc --edition 2021 --test main.rs -o /tmp/day020_test && /tmp/day020_test
rustc --edition 2021 main.rs -o /tmp/day020 && /tmp/day020
```
