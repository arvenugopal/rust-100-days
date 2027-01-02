# AI 03: Text to Tokens

**Goal:** turn sentences into lists of whole numbers, because models only work with numbers.

## Words to know
- **Token:** one piece of text the model treats as a unit. Here a token is a word; large language models use smaller pieces ("sub-words").
- **Tokenizer:** the code that splits text into tokens.
- **Vocabulary (vocab):** the list of every token the model knows, each with a number called its **id**.
- **Encode / decode:** text to ids, and ids back to text.
- **Special tokens:** reserved ids with a job of their own. We use `<pad>` (id 0, filler for short sentences, lesson 10) and `<unk>` (id 1, "unknown", for words not in the vocabulary).
- **Corpus:** the collection of text used to build the vocabulary and train the model.

## Theory
**Step 1: normalise.** Make text consistent so "Great", "great" and "GREAT!" become the same token: lowercase it and drop punctuation. Keep apostrophes so "isn't" stays one word. Each choice here changes what the model can learn; write it down and use the same rules at training time and at prediction time.

**Step 2: split.** Split on anything that isn't a letter, a digit or an apostrophe. `"Great food, friendly staff!"` becomes `["great", "food", "friendly", "staff"]`.

**Step 3: build the vocabulary** from the training corpus only:
- count how often each word appears,
- drop words seen fewer than `min_count` times (rare words are often typos and make the vocab bigger without helping),
- sort by count (most common first), breaking ties alphabetically so the ids are the same every run,
- give ids after the special tokens: `<pad>` = 0, `<unk>` = 1, then 2, 3, ...

**Step 4: encode.** Look each word up; a word that isn't in the vocabulary gets the `<unk>` id. Never crash on a new word: real users always type something the model hasn't seen.

**Why not ids in order of first appearance?** That works, but then the vocabulary depends on the order of the corpus. Sorting by count and then by word makes it reproducible, and putting frequent words first means you can cut the vocabulary to the top N words easily.

**Sub-word tokenizers.** Large models use methods such as byte-pair encoding (BPE), which split rare words into common pieces ("unfriendly" might become "un" + "friendly"), so there are no unknown words at all. The Rust `tokenizers` crate (used behind many Python libraries) does this. The idea of vocab, ids, encode and decode is the same.

## The dataset for this track
Short review-style sentences written for this course, each marked positive (1) or negative (0). Lessons 04, 10, 11 and 14 use the same ones.

## Code in `main.rs`
- `normalise_and_split(text)` does steps 1 and 2.
- `Vocab::build(texts, min_count)` does step 3.
- `vocab.encode(text)` and `vocab.decode(ids)` convert both ways.
- `unknown_rate(vocab, texts)` measures how many words in new text are unknown, a quick health check for a vocabulary.

## Exercise
Write `Vocab::encode(&self, text: &str) -> Vec<usize>` so known words get their id and unknown words get `UNK` (1). Then build a vocabulary with `min_count = 2` and see which words turn into `<unk>`.

## Run it
```bash
cd ai/ai03
rustc --edition 2021 --test main.rs -o /tmp/ai03_test && /tmp/ai03_test
rustc --edition 2021 main.rs -o /tmp/ai03 && /tmp/ai03
```
