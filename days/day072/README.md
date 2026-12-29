# Day 072: Token Counting & Budgets

**Goal:** estimate how many tokens text uses, and fit a conversation into a model's limit while keeping room for the answer.

## Theory
- Models read text as **tokens**: pieces of words. In English one token is roughly 4 characters or three quarters of a word. Exact counts need the model's own tokenizer; for budgeting, a careful estimate is usually enough.
- A model has a **context window**: the most tokens it can take, counting the prompt *and* the reply. Reserve room for the reply first, then fill the rest.
- Paid APIs charge per token, in and out, so the same counting gives you a cost estimate.
- When a conversation gets too long, something has to go. Common choices: always keep the system message, keep the newest messages, drop the oldest; or summarise old messages into one.
- When a single document is too long, cut it at a word boundary and mark that it was cut, so neither the model nor the reader thinks it is complete.
- Count with a margin. An estimate that is 10% low can still overflow.

## Code in `main.rs`
- `estimate_tokens` counts words and punctuation, and takes the larger of that and characters divided by 4.
- `fit_history` keeps the system message and as many of the newest messages as fit in `limit - reserve_for_answer`.
- `truncate_to` cuts text to a token budget at a word boundary and adds `[cut]`.
- `cost_cents` turns token counts into a price from per-million rates.

## Exercise
Write `split_into_chunks(text, max_tokens)` that splits a long text into pieces that each fit the budget, cutting only between words. Test that every chunk fits and that joining them gives back all the words.

## Run it
```bash
cd days/day072
rustc --edition 2021 --test main.rs -o /tmp/day072_test && /tmp/day072_test
rustc --edition 2021 main.rs -o /tmp/day072 && /tmp/day072
```
