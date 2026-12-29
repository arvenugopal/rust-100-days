# Day 059: State Machine Pattern

**Goal:** model something that moves through stages as a state machine, so illegal moves are rejected, and then make them impossible to write at all.

## Theory
- A **state machine** has a fixed set of states and a fixed set of allowed moves between them. An order goes Draft, Placed, Paid, Shipped, Delivered, and can be Cancelled only before it ships.
- Way 1: an `enum` for the state, and one `match` on `(state, event)` that lists every allowed move. Anything not listed is an error. Adding a state makes the compiler point at every `match` you must update.
- Way 2, the **typestate** pattern: each state is its own type, and moves are methods that consume `self` and return the next type. `Draft::place()` returns `Placed`, and `Shipped` simply has no `cancel` method. Illegal moves don't compile.
- Way 1 suits data loaded at run time (from a database or a request). Way 2 suits code paths you control, where you want the compiler to catch mistakes.
- Keep a history of moves if you need an audit trail.

## Code in `main.rs`
- `Order` holds a `State` and a history. `apply(event)` checks the move in one `match` and returns an error for anything else.
- The `typestate` module has `Draft`, `Placed`, `Paid` and `Shipped` as separate types; the comment in `main` shows a call that would not compile.

## Exercise
Add a `Refund` event that is allowed only from `Delivered` and leads to a new `Refunded` state. Add tests for a refund that works and one that is rejected.

## Run it
```bash
cd days/day059
rustc --edition 2021 --test main.rs -o /tmp/day059_test && /tmp/day059_test
rustc --edition 2021 main.rs -o /tmp/day059 && /tmp/day059
```
