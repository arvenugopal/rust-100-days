# Day 020: Match & Exhaustiveness

**Goal:** branch on shape and value, and let the compiler check you covered every case.

## Theory
- `match value { pattern => result, ... }` tries arms top to bottom and runs the first that fits. It's an expression, so it returns a value.
- **Exhaustive:** every possible value must be covered. Add a variant to an enum and every `match` that misses it stops compiling. That's the main reason to prefer enums over strings.
- Patterns: literals (`0`), alternatives (`1 | 3 | 5`), ranges (`10..=99`), bindings (`n @ 2..=9`), tuples (`(Created, Pay)`), wildcard (`_`).
- **Guards** add a condition: `t if t >= 35 => ...`.
- Matching on a tuple of `(state, event)` is a clean way to write a state machine.
- `if let Pattern = value { }` is a short form when only one arm matters.

## Code in `main.rs`
- `next_state` is an order state machine: Created, Paid, Shipped, Delivered, Cancelled.
- `describe` uses literals, `|`, ranges and `@`.
- `weather_advice` uses match guards.

## Exercise
Write `next_state(state: OrderState, event: OrderEvent) -> OrderState`: Pay moves Created to Paid, Ship moves Paid to Shipped, Deliver moves Shipped to Delivered, Cancel works only from Created or Paid, and anything else leaves the state as it was. Then add a variant `Returned` and see what the compiler says about your matches.

## Run it
```bash
cd days/day020
rustc --edition 2021 --test main.rs -o /tmp/day020_test && /tmp/day020_test
rustc --edition 2021 main.rs -o /tmp/day020 && /tmp/day020
```
