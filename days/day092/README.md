# Day 092: Citation Formatting

**Goal:** turn the model's [n] markers into a tidy answer with a numbered reference list, renumbered in order of use, and flag sentences that cite nothing.

## Theory
- A grounded answer is only as useful as its **citations**: the reader should be able to see where each claim came from.
- The model writes markers like `[2]` that point at prompt sources. Before showing the answer:
  1. **Parse** the markers, including grouped ones like `[1, 3]`.
  2. **Renumber** them in order of first use, so the reader sees [1], [2], [3] rather than [3], [1].
  3. **Map** each to its source (document and chunk) and list only the sources actually cited.
  4. **Drop or flag** markers that point at no source (Day 91), which usually means the model made something up.
- A sentence with **no** citation in a grounded answer is a warning sign: either common filler ("Thanks for asking") or an unsupported claim. Flag them for review.
- Keep the rendering separate from the parsing, so the same result can become plain text, Markdown with links, or JSON for an app.

## Code in `main.rs`
- `Citation` maps a renumbered marker to a source id and title.
- `format_answer` rewrites the markers, removes invalid ones and returns the new text plus the references in order.
- `render` prints the answer followed by a numbered reference list.
- `SOURCES` stands in for the source list from Day 91's prompt.

## Exercise
Write `uncited_sentences(answer)` that returns the sentences with no `[n]` marker, ignoring short courtesy sentences of three words or fewer. Test it.

## Run it
```bash
cd days/day092
rustc --edition 2021 --test main.rs -o /tmp/day092_test && /tmp/day092_test
rustc --edition 2021 main.rs -o /tmp/day092 && /tmp/day092
```
