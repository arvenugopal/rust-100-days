# Day 087: Stopword Filtering

**Goal:** turn text into clean search terms: lowercase words, without stopwords, with simple stemming so related word forms match.

## Theory
- Search works on **terms**, not raw text. The steps are usually: split into words, lowercase, drop punctuation, remove **stopwords**, and reduce words to a common **stem**.
- **Stopwords** (the, is, and, of, to ...) appear in nearly every document, so they add noise to matching. Removing them makes scores depend on the words that matter.
- **Stemming** maps forms of a word to one key: `returns`, `returned` and `returning` all become `return`. A few simple suffix rules get most of the benefit; real systems use the Porter or Snowball stemmer.
- Use the **same** steps for documents and for questions, or they won't match.
- Be careful with short words and numbers: `30` (days) or `5` (percent) may matter for a shop question, so keep digits.
- Embedding models (vector search) do their own tokenising, but these steps are still how keyword search, filters and many quick prototypes work.

## Code in `main.rs`
- `tokens` splits on anything that isn't a letter or digit and lowercases.
- `STOPWORDS` is a short English list, checked with a binary search on the sorted array.
- `stem` removes a few common suffixes, with a minimum stem length so short words aren't broken.
- `terms` runs the whole pipeline; `main` shows it on a question and a document.

## Exercise
Add a rule to `stem` that turns `-ies` into `-y` (`deliveries` to `delivery`, `policies` to `policy`), make sure `series` is left alone with a short exception list, and add tests.

## Run it
```bash
cd days/day087
rustc --edition 2021 --test main.rs -o /tmp/day087_test && /tmp/day087_test
rustc --edition 2021 main.rs -o /tmp/day087 && /tmp/day087
```
