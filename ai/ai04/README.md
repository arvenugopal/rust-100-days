# AI 04: Learning Word Weights

**Goal:** build a first working text classifier by counting. It "learns" a number for each word from examples, then adds those numbers up to judge a new sentence.

## Words to know
- **Label:** the right answer for a training example: 1 for positive, 0 for negative.
- **Training set / test set:** examples the model learns from, and different examples kept aside to check it. Testing on the training set only shows memory, not understanding.
- **Weight:** a number the model learned. Here each word gets one: above 0 leans positive, below 0 leans negative, near 0 means "tells us nothing".
- **Bias:** a starting score before any word is read.
- **Smoothing:** adding a small count to every word so a word seen only on one side doesn't get an infinite weight.
- **Accuracy:** the share of test examples the model gets right.

## Theory
**Idea.** If "friendly" appears in many positive examples and few negative ones, it's a positive clue. If "and" appears equally in both, it's no clue at all. So give each word a weight that compares how often it shows up on each side.

**Turning counts into a weight.**
1. Count each word in positive sentences (`pos`) and in negative sentences (`neg`).
2. Turn counts into rates: how likely a random positive word is to be this word, and the same for negative. Add 1 to every count first (smoothing), so a word with `neg = 0` gets a large but finite weight.
3. The weight is the **log of the ratio** of those rates:

```text
weight(word) = ln( (pos + 1) / (total_pos_words + V) )  -  ln( (neg + 1) / (total_neg_words + V) )
```

where `V` is the vocabulary size. The log turns "twice as likely" into +0.69 and "half as likely" into -0.69, so weights can simply be **added** across a sentence.

4. The bias is `ln(positive examples / negative examples)`: if the training data is mostly positive, lean positive before reading anything.

**Predicting.** `score = bias + sum of the weights of the words in the sentence`. Unknown words add 0. If `score > 0`, predict positive.

This method is known as **naive Bayes**. "Naive" because it treats each word as independent and ignores order: "not good" is scored as "not" + "good". It's fast, needs little data, and is a good baseline: later models should beat it, or they're not worth their extra complexity.

**Check on unseen data.** Always measure accuracy on a test set the model never saw. If training accuracy is much higher than test accuracy, the model memorised instead of learning (**overfitting**).

## Code in `main.rs`
- `WordWeights::train(examples)` counts and computes every weight and the bias.
- `score(text)` and `predict(text)` judge a sentence.
- `explain(text)` lists each word's contribution, so you can see *why* the model decided.
- `accuracy(model, examples)` measures it on any set.

## Exercise
Write `predict(&self, text: &str) -> u8` returning 1 when `score(text) > 0.0`. Then add a test sentence with "not" in it, such as "not friendly", and see how the naive model gets it wrong. That's the weakness lessons 09 and 11 start to fix.

## Run it
```bash
cd ai/ai04
rustc --edition 2021 --test main.rs -o /tmp/ai04_test && /tmp/ai04_test
rustc --edition 2021 main.rs -o /tmp/ai04 && /tmp/ai04
```
