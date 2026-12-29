# Day 077: Max-Step Guards

**Goal:** stop an agent that is stuck: limit steps and tool calls, catch repeated identical calls, and give up after repeated bad output, always saying why it stopped.

## Theory
- An agent is a loop driven by something you don't control. Without limits, one confused model can call tools forever and run up a bill.
- **Max steps**: the hard ceiling on model turns.
- **Repeated call detection**: the same tool with the same arguments twice in a row almost always means the model is stuck. Stop, or at least tell it.
- **Bad output limit**: a few unparseable replies in a row means the model isn't following the format; stop rather than burn more steps.
- **Tool budget**: limit total tool calls, or total cost, separately from steps, because some tools are expensive.
- Return a typed **stop reason** (`Answered`, `MaxSteps`, `RepeatedCall`, ...) instead of a bare `None`. The caller can then show the right message, alert someone, or retry with a different model, and your metrics (Day 99) can count each reason.

## Code in `main.rs`
- `Guards` holds the limits. `run_guarded` is Day 76's loop with every guard checked in one place.
- `Stop` is the reason the run ended; `Outcome` carries it with the answer (if any) and the steps.
- The tests use `ScriptedModel` to drive each guard on purpose.

## Exercise
Add a `max_same_tool` guard: stop with `Stop::ToolOveruse(name)` when any single tool has been called more than that many times in a run, even with different arguments.

## Run it
```bash
cd days/day077
rustc --edition 2021 --test main.rs -o /tmp/day077_test && /tmp/day077_test
rustc --edition 2021 main.rs -o /tmp/day077 && /tmp/day077
```
