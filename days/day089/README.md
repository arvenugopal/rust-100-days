# Day 089: Cosine / Overlap Scoring

**Goal:** measure how close a question is to a document by comparing their term vectors with cosine similarity and word overlap.

## Theory
- With documents and questions as term vectors (Day 88), "how similar are these?" becomes arithmetic.
- **Dot product**: multiply the weights of terms both vectors share and add them up. Bigger means more shared, important terms.
- **Cosine similarity** divides the dot product by both vectors' lengths: `cos = a·b / (|a| × |b|)`. The result runs from 0 (nothing shared) to 1 (same direction), and a long document doesn't win just by having more words.
- **Jaccard overlap** ignores weights: the number of shared terms divided by the number of distinct terms in either. It is simple and easy to explain, but treats "the" and "refund" alike unless stopwords are removed.
- Always guard against empty vectors: their length is 0, and dividing by it gives NaN. Return 0.0 instead.
- Embedding search uses the same cosine formula, only on dense vectors of a few hundred numbers produced by a model.

## Code in `main.rs`
- `dot`, `norm` and `cosine` work on the sparse `Vector` maps; iterating the smaller map keeps `dot` fast.
- `jaccard` compares the sets of terms.
- `main` scores three questions against every help page and prints both measures side by side.

## Exercise
Add the **Dice coefficient**, `2 × |A ∩ B| / (|A| + |B|)`, next to Jaccard, show it in `main`, and test that for the same sets it is always at least as large as Jaccard.

## Run it
```bash
cd days/day089
rustc --edition 2021 --test main.rs -o /tmp/day089_test && /tmp/day089_test
rustc --edition 2021 main.rs -o /tmp/day089 && /tmp/day089
```
