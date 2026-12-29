# Day 097: Rollback on Failure

**Goal:** undo the steps that already succeeded when a later step fails, in reverse order, and record anything that couldn't be undone.

## Theory
- A task that changes several things (reserve a hotel, book a train, charge a card) can fail halfway. Leaving the first changes in place leaves a mess: a hotel booked for a trip that isn't happening.
- The **saga** pattern gives each step an **undo** (a compensating action): cancel the hotel, cancel the ticket, refund the card.
- Run the steps in order. If one fails, run the undo of every step that succeeded, **newest first**, because later steps often depend on earlier ones.
- An undo can fail too. Don't stop: try the rest, and record what couldn't be undone so a person can fix it. That record is the most important output of a failed run.
- Undo actions should be safe to repeat (**idempotent**): cancelling an already-cancelled booking is fine. Then a retry after a crash can't do harm.
- Some steps have no undo (an email already sent). Put them **last**, after everything that might fail.

## Code in `main.rs`
- `SagaStep` has a name, a `run` that returns an id (like a booking reference) and an `undo` that takes that id.
- `run_saga` runs the steps, and on failure undoes the completed ones in reverse, collecting an `Outcome` with what was undone and what wasn't.
- `World` stands in for the outside services, recording every booking and cancellation so tests can check the end state.

## Exercise
Make `run_saga` retry a failing undo once before recording it as not undone. Test it with an undo that fails the first time only.

## Run it
```bash
cd days/day097
rustc --edition 2021 --test main.rs -o /tmp/day097_test && /tmp/day097_test
rustc --edition 2021 main.rs -o /tmp/day097 && /tmp/day097
```
