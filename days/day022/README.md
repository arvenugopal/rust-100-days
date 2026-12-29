# Day 022: if let & while let

**Goal:** use short pattern matches for the one case you care about.

## Theory
- `if let Some(x) = value { .. }` runs the block only when the pattern matches. Add `else` for the other case.
- `while let Some(job) = stack.pop() { .. }` loops until the pattern stops matching. It fits stacks, queues and channels.
- `let Some(x) = value else { return ...; };` (**let-else**) binds `x` for the rest of the function or leaves early. It keeps the happy path unindented.
- Use `match` when two or more cases matter; use these forms when one does.
- Patterns work on any enum, not only `Option`: `if let Notice::Urgent(msg) = n`.

## Code in `main.rs`
- `urgent_count` uses `if let` on an enum variant.
- `run_jobs` drains a Vec as a stack with `while let`.
- `name_from` uses `let else`.
- `retry_queue` works through a `VecDeque` of tasks, putting failures back on the queue until they run out of tries.

## Exercise
Write `retry_queue(tasks, max_tries, succeeds_on_try) -> (succeeded, gave_up)` with `while let Some(..) = queue.pop_front()`. A failed task goes back with its attempt count plus one, until it reaches `max_tries`.

`fake_run` is a stand-in: tasks named "flaky-*" pass on their second try, "broken-*" never pass.

## Run it
```bash
cd days/day022
rustc --edition 2021 --test main.rs -o /tmp/day022_test && /tmp/day022_test
rustc --edition 2021 main.rs -o /tmp/day022 && /tmp/day022
```
