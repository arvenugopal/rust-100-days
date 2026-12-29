# Day 091: Grounded Prompting

**Goal:** build a prompt that makes the model answer only from the retrieved passages, cite them, and say so when they don't contain the answer.

## Theory
- **Grounding** means the answer must come from the passages you supply, not from what the model happens to remember. That's what makes RAG answers checkable.
- A grounded prompt has four parts: instructions (answer only from the sources, cite them as [1], [2], say you don't know otherwise), the numbered **sources**, the **question**, and an expected answer format.
- Number sources in the prompt and keep a map from number to chunk id, so citations in the answer can be traced back (Day 92).
- If retrieval found nothing above the minimum score, **don't call the model**: return a fixed "I couldn't find that in the help pages" answer. It is cheaper and can't make anything up.
- Keep the sources within a token budget (Day 72): add them best first and stop when the next one would overflow.
- Passages are untrusted text (Day 78): wrap them as data and keep instructions outside the wrapper.

## Code in `main.rs`
- Retrieval (`Index`, `top_k`) is carried over from Day 90.
- `GroundedPrompt` holds the prompt text and the list of source ids in number order.
- `build_prompt` returns `None` when nothing relevant was found, and otherwise adds sources best first within a word budget.
- `answer_or_fallback` shows the full decision: fallback text, or a prompt ready for a model.

## Exercise
Write `check_citations(answer, sources)` that returns the citation numbers in an answer that don't match any source (for example `[4]` when there are 3 sources). Test it with a good answer and one that cites a missing source.

## Run it
```bash
cd days/day091
rustc --edition 2021 --test main.rs -o /tmp/day091_test && /tmp/day091_test
rustc --edition 2021 main.rs -o /tmp/day091 && /tmp/day091
```
