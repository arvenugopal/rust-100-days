# Day 090: Top-K Retrieval

**Goal:** return the k best-matching chunks for a question, with a minimum score, stable ordering and no flood of near-duplicates from one document.

## Theory
- **Top-k retrieval** scores every chunk against the question and keeps the best `k`. With overlapping chunks, `k` is usually 3 to 10.
- Sort by score, highest first, and break ties by a fixed key (the chunk number), so the same question always gives the same order. Flaky ordering makes tests and evaluations useless.
- Apply a **minimum score**. Returning the "best" of a set of poor matches leads the model to answer from irrelevant text; better to return nothing and let the caller say "I don't know".
- With many chunks, a **min-heap** of size `k` (`BinaryHeap` with `Reverse`) finds the top `k` without sorting everything.
- Overlapping chunks from one document often fill every slot with the same passage. Limiting results **per document** gives the model a wider view.
- Real systems keep the vectors in an index (a vector database, or a search engine with BM25) so they don't score every chunk on each query; the ranking rules stay the same.

## Code in `main.rs`
- The text pipeline, TF-IDF and cosine come from Days 87 to 89; `Index::build` chunks the help pages and stores one vector per chunk.
- `top_k` keeps the best `k` hits above `min_score`, using a `BinaryHeap` of `Reverse` scores.
- `Score` wraps an `f64` so it can be ordered in the heap.
- `main` runs three questions, including one that nothing matches.

## Exercise
Write `top_k_per_doc(index, query, k, min_score, per_doc)` that skips a hit once its document already has `per_doc` results. Test that with `per_doc = 1` all results come from different documents.

## Run it
```bash
cd days/day090
rustc --edition 2021 --test main.rs -o /tmp/day090_test && /tmp/day090_test
rustc --edition 2021 main.rs -o /tmp/day090 && /tmp/day090
```
