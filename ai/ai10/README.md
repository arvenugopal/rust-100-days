# AI 10: Batching and Padding

**Goal:** group sentences of different lengths into fixed-size blocks that a model can process together, and keep track of which positions are real words and which are filler.

## Words to know
- **Batch:** a group of examples processed in one go, for example 4 sentences at a time.
- **Padding:** filler tokens (`<pad>`, id 0 from lesson 03) added to short sentences so every row in a batch has the same length.
- **Truncation:** cutting sentences that are longer than a maximum length.
- **Mask (attention mask):** a row of 1s and 0s beside each padded sentence: 1 = real token, 0 = padding.
- **Bucketing:** putting sentences of similar length in the same batch to reduce padding.

## Theory
**Why batch?** Processing many examples at once turns many small vector operations into one matrix multiplication (lesson 07), which CPUs and GPUs do far faster per example. Training also uses the average gradient over a batch, which is smoother than one example at a time and cheaper than the whole dataset (**mini-batch gradient descent**).

**Why pad?** A matrix has the same number of columns in every row, but sentences have different lengths:

```text
ids                          padded (length 5)      mask
[7, 3, 12]                   [7, 3, 12, 0, 0]       [1, 1, 1, 0, 0]
[5, 9, 2, 14, 6]             [5, 9, 2, 14, 6]       [1, 1, 1, 1, 1]
[8, 4]                       [8, 4, 0, 0, 0]        [1, 1, 0, 0, 0]
```

**Why the mask matters.** Padding isn't data. If the model averages a sentence's word vectors and includes the padding, a short sentence gets "watered down" by zeros, and its meaning changes just because it sat in a batch with a long one. Every step that combines positions (averaging, attention in large models, the loss) must use the mask to ignore padding. Lesson 11 shows the wrong and right answers side by side.

**Choosing the length.**
- Pad to the **longest sentence in the batch** (dynamic padding): least waste.
- Or pad to a fixed **maximum length** and truncate longer sentences: simpler shapes, needed when a model has a hard limit (large language models have a "context window").
- Truncation loses information, so pick a maximum that covers most of your data. Measure it: check what share of sentences would be cut.

**Bucketing.** If one batch holds a 3-word and a 40-word sentence, 37 positions of the short one are wasted work. Sorting by length before splitting into batches groups similar lengths, so much less padding is needed. (In training, shuffle the batches afterwards so the model doesn't always see short sentences first.)

## Code in `main.rs`
- `pad_or_truncate(ids, len)` returns the padded row and its mask.
- `pad_batch(seqs)` pads a batch to its longest sentence.
- `batches(items, size)` splits a list into batches; the last one may be smaller.
- `padding_share(batch)` measures how much of a padded batch is filler.
- `bucketed(seqs, size)` sorts by length, then batches.

## Exercise
Write `pad_or_truncate(ids: &[usize], len: usize) -> (Vec<usize>, Vec<u8>)`. Check a short sentence gets zeros and a mask ending in 0s, a long one is cut, and an empty one becomes all padding with an all-zero mask. Then compare `padding_share` for plain batches and bucketed batches of the track's dataset.

## Run it
```bash
cd ai/ai10
rustc --edition 2021 --test main.rs -o /tmp/ai10_test && /tmp/ai10_test
rustc --edition 2021 main.rs -o /tmp/ai10 && /tmp/ai10
```
