# AI 11: Embeddings and Masked Pooling

**Goal:** give every word a small learned vector (an embedding), combine a sentence's vectors into one with masked average pooling, and train the whole thing end to end as a text classifier. This is the small model the track has been building towards.

## Words to know
- **Embedding:** a short list of numbers that stands for a word, such as 8 numbers for "friendly". Words used in similar ways end up with similar vectors.
- **Embedding table:** a matrix with one row per word in the vocabulary. Looking up a word = taking the row at its id.
- **Pooling:** combining many vectors into one. **Mean pooling** takes their average.
- **Masked pooling:** averaging only the real tokens, using the mask from lesson 10, so padding doesn't count.
- **End-to-end training:** the embeddings and the classifier are trained together by the same gradient descent.

## Theory
**From ids to vectors.** An id like 13 is just a label; "13 is bigger than 12" means nothing. An embedding replaces each id with a vector whose numbers the model learns. After training, the numbers carry meaning for the task: here, positive words drift one way and negative words the other.

**The model.**

```text
"friendly staff <pad>" -> ids [15, 29, 0] -> mask [1, 1, 0]
        │ look up rows of the embedding table E
        ▼
 [e15, e29, e0] ──► masked mean: (e15 + e29) / 2 ──► pooled vector (8 numbers)
                                                          │
                                  p = sigmoid(w · pooled + b)  = chance it's positive
```

**Why the mask matters, in numbers.** Averaging `[2, 4]` gives 3. If the sentence was padded to length 4 with zero vectors and you average all four positions, you get 1.5: the same sentence now looks half as strong, only because of the batch it was in. Divide by the number of *real* tokens and the answer is always 3. `main.rs` prints both.

**Training.** The loss is binary cross-entropy (lesson 09), and the backward pass follows the arrows in reverse:
1. `d_out = p - y` (as in lesson 09).
2. Classifier: `dL/dw = d_out · pooled`, `dL/db = d_out`.
3. Pooled vector: `d_pooled = d_out · w`.
4. Each real token's embedding row receives `d_pooled / (number of real tokens)`. Padding positions get nothing, because the mask left them out of the average.

Only the rows of words that appear in a batch change in each step. That's how large models train huge embedding tables efficiently.

**`<unk>` and `<pad>`.** Their rows start at zero. `<pad>` never takes part (it's masked). `<unk>` never appears in training, so it stays zero and simply adds nothing; an unknown word then dilutes the average a little, which is a reasonable "don't know".

**Seeing what was learned.** The classifier's weight vector `w` points in the "positive" direction. Projecting a word's embedding onto it (`w · e_word`) gives that word a score, a learned version of lesson 04's hand-counted weights.

## Code in `main.rs`
- `Vocab` and `pad_or_truncate` come from lessons 03 and 10.
- `masked_mean(vectors, mask)` and `unmasked_mean` show the right and wrong pooling.
- `TextModel::new(vocab_size, dim, rng)`, `forward(ids, mask)` and `train_batch(batch, learning_rate)`.
- `train(...)` runs mini-batches of 4 for many epochs; `accuracy` checks the test set.
- `word_score(word)` shows what each word's embedding learned.

## Exercise
Write `masked_mean(vectors: &[Vec<f64>], mask: &[u8]) -> Vec<f64>`. Check that padding the same sentence to different lengths gives exactly the same pooled vector, and that an all-padding row returns a zero vector instead of dividing by zero.

## Run it
```bash
cd ai/ai11
rustc --edition 2021 --test main.rs -o /tmp/ai11_test && /tmp/ai11_test
rustc --edition 2021 main.rs -o /tmp/ai11 && /tmp/ai11
```
