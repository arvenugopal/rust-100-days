# Day 088: Term Frequency

**Goal:** score how important each word is to a document with term frequency and inverse document frequency (TF-IDF).

## Theory
- **Term frequency (TF)**: how often a term appears in a document, divided by the document's length so long documents don't win just by being long.
- **Document frequency (df)**: in how many documents a term appears at all.
- **Inverse document frequency (IDF)**: rare terms are more telling than common ones. A smoothed form is `ln((1 + N) / (1 + df)) + 1`, where N is the number of documents; the `+1`s keep it finite and positive.
- **TF-IDF** = TF × IDF. A word that is frequent in this document but rare elsewhere gets a high weight; "rupees", which is everywhere in a shop's help pages, gets a low one.
- Each document becomes a **sparse vector**: a map from term to weight, with only the terms it contains. Day 89 compares these vectors.
- TF-IDF is old, fast and needs no model, and it is still a strong baseline. Modern systems often combine it (or its cousin BM25) with embedding search.

## Code in `main.rs`
- The text pipeline (tokens, stopwords, stems) is copied from Day 87.
- `term_counts`, `tf`, `idf` and `tfidf` build the weights as `BTreeMap<String, f64>` so output order is stable.
- `main` prints the IDF of a few terms and the top terms of each help page.

## Exercise
Write `top_terms(vector, n)` that returns the `n` highest-weighted terms, breaking ties alphabetically, and use it in `main`. Add a test with a tie.

## Run it
```bash
cd days/day088
rustc --edition 2021 --test main.rs -o /tmp/day088_test && /tmp/day088_test
rustc --edition 2021 main.rs -o /tmp/day088 && /tmp/day088
```
