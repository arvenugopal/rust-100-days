# Day 086: Document Chunking

**Goal:** split documents into overlapping chunks small enough to search and to fit in a prompt.

## Theory
- **RAG** (retrieval-augmented generation) answers questions from your own documents: find the passages that match the question, then give only those to the model. Days 86 to 92 build each part; `projects/day100_rag_assistant` puts them together.
- Whole documents are too long to put in a prompt and too broad to match well, so they are cut into **chunks** of a few dozen to a few hundred words.
- **Overlap** repeats the last few words of one chunk at the start of the next, so a sentence that falls on a boundary still appears whole in one of them.
- Smaller chunks match more precisely but carry less context; larger ones the opposite. Start around 100 to 300 words and measure (Day 98).
- Keep **metadata** with each chunk: which document it came from, its position and where it starts. Day 92 uses this for citations.
- Cutting at sentence or paragraph boundaries reads better than cutting mid-sentence; a simple word window is the fallback for long sentences.

## Code in `main.rs`
- `chunk_words` makes windows of `size` words that move forward by `size - overlap` each time, and rejects an overlap that is not smaller than the size.
- `Chunk` records the document id, chunk number, starting word and the text.
- `chunk_sentences` groups whole sentences until the next one would exceed the limit.
- The document set is a small shop help centre: returns, shipping, opening hours, gift cards and membership.

## Exercise
Make `chunk_sentences` handle a single sentence that is longer than the limit by splitting that sentence with `chunk_words` (no overlap), so no chunk is ever over the limit. Add a test.

## Run it
```bash
cd days/day086
rustc --edition 2021 --test main.rs -o /tmp/day086_test && /tmp/day086_test
rustc --edition 2021 main.rs -o /tmp/day086 && /tmp/day086
```
