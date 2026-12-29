# Day 098: Eval Harness

**Goal:** measure how well a system answers with a fixed set of test cases and checks, and compare two versions to catch regressions.

## Theory
- Unit tests check code paths. An **evaluation** (eval) checks behaviour on realistic inputs: does the assistant answer the questions people actually ask, correctly?
- An eval set is a list of **cases**: an input and one or more **checks** on the output. Exact match is rarely right for text; use checks like "contains", "doesn't contain", "number within a tolerance", "says I don't know".
- Run every case, record pass or fail per check, and report a **score**. Keep failures with their output, because the reason matters more than the number.
- Compare versions on the **same** cases. A new version that scores higher overall but fails cases the old one passed has **regressions**; list them before shipping.
- Tag cases (returns, delivery, refusals) so you can see which area got better or worse.
- Keep the set growing: every real failure you find becomes a new case. With a real model, run each case a few times, since answers vary.

## Code in `main.rs`
- `Check` has `Contains`, `NotContains`, `NumberNear` and `SaysUnknown`; `check_passes` applies one.
- `answer_v1` and `answer_v2` are two versions of a simple help-desk answerer; v2 fixes some answers and breaks one.
- `run_eval` scores a version and `regressions` lists cases that v1 passed and v2 fails.

## Exercise
Add a `by_tag` report that shows passed/total for each tag, and print it for both versions. Test it.

## Run it
```bash
cd days/day098
rustc --edition 2021 --test main.rs -o /tmp/day098_test && /tmp/day098_test
rustc --edition 2021 main.rs -o /tmp/day098 && /tmp/day098
```
