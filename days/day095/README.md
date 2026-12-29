# Day 095: Reviewer Agent

**Goal:** check a draft against clear rules before it goes out, send it back with specific fixes, and stop after a few rounds.

## Theory
- A **reviewer** checks another agent's output before anyone relies on it. Writing and checking are different jobs; splitting them catches mistakes the writer can't see in its own work.
- Make the checks **concrete**: required facts present (date, place, RSVP), numbers that match the source, a length limit, no forbidden phrases. Vague checks ("is it good?") give vague results.
- The reviewer returns a **verdict**: approve, or revise with a list of issues. Each issue should say what's wrong and what would fix it, so the writer can act on it.
- Run writer and reviewer in a loop, with a **round limit**. If the draft still fails after a few rounds, stop and hand it to a person rather than looping.
- Rule-based checks are cheap and predictable. In AI systems a second model is often the reviewer for things rules can't check (tone, clarity), but keep the rule checks too: they don't drift.

## Code in `main.rs`
- `Facts` holds what the invitation must say: name, date, place and RSVP number.
- `review` runs every check and collects `Issue`s; `Verdict` is `Approve` or `Revise(issues)`.
- `write` is a simple writer that produces a first draft and fixes each issue it is given: it adds a sentence for a missing fact and drops a sentence with a banned word.
- `write_and_review` loops up to a round limit and reports how many rounds it took.

## Exercise
Add a check that flags any word written in ALL CAPITALS longer than three letters (shouting), with the fix "write it in normal case", and teach `write` to fix it. Test both.

## Run it
```bash
cd days/day095
rustc --edition 2021 --test main.rs -o /tmp/day095_test && /tmp/day095_test
rustc --edition 2021 main.rs -o /tmp/day095 && /tmp/day095
```
