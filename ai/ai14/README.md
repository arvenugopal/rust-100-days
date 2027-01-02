# AI 14: Putting It Together, Saving the Model, and Next Steps

**Goal:** run the whole text classifier from raw sentence to prediction in one program, save the trained model to a file and load it back, and know which Rust libraries to reach for next.

## Words to know
- **Pipeline:** the chain of steps from raw input to answer.
- **Serialisation:** turning a model in memory into a file (and **deserialisation**, the reverse).
- **Reproducible:** the same code and seed give exactly the same model every time.
- **Inference:** using a trained model on new input, usually in a different program from the one that trained it.

## Theory
**The full pipeline**, each step from an earlier lesson:

| Step | Lesson | What happens to "Friendly staff!" |
|---|---|---|
| normalise and split | 03 | `["friendly", "staff"]` |
| vocabulary lookup | 03 | `[15, 29]` (unknown words become 1) |
| pad and mask | 10 | `[15, 29, 0, 0, 0, 0, 0, 0]`, mask `[1, 1, 0, 0, 0, 0, 0, 0]` |
| embedding lookup | 11 | eight 8-number vectors |
| masked mean pooling | 11 | one 8-number vector |
| weighted sum, sigmoid | 05, 06 | one probability, such as 0.98 |
| training by gradient descent | 08, 09, 11 | adjusts the embeddings, `w` and `b` |
| checking and timing | 12, 13 | proves the maths and measures speed |

**Saving a model.** A trained model is just numbers plus the vocabulary that gives ids their meaning. Save **both**: a model loaded with a different vocabulary reads the wrong rows and gives nonsense without any error. The format here is plain text, one item per line, with a version line at the top so a future format change can be detected:

```text
textclassifier v1
dim 8
bias 0.0123
weights 0.51 -0.33 ...
word <pad> 0 0 0 0 0 0 0 0
word and -0.21 0.08 ...
```

Plain text is easy to read and diff, and `f64`'s `Display` round-trips exactly (lesson 12). Real projects use compact binary formats: **safetensors** (the common format for sharing model weights, with a Rust crate of the same name), JSON via `serde` for small configs, and **ONNX** to move a model between frameworks. The rules stay the same: store a version, the shapes and the vocabulary, and check everything when loading rather than trusting the file.

**Train once, predict many times.** Training and inference are usually separate programs: a training job writes the file, and a small, fast service loads it and answers requests. That service is where Rust shines: one binary, quick start-up, low memory, no garbage-collector pauses.

**What this model can't do.** It ignores word order ("not good" vs "good"), and it only knows words from 12 sentences. Bigger data, sub-word tokens, and models that look at word order (recurrent networks, or attention in transformers) fix that, built from the same pieces you've now written by hand.

## The Rust AI ecosystem
Now that you know what happens underneath, these crates will feel familiar:

| Need | Crates | Relates to lesson |
|---|---|---|
| n-dimensional arrays | `ndarray`, `nalgebra` | 07 |
| deep learning (training and inference) | `candle` (from Hugging Face), `burn`, `tch` (PyTorch bindings) | 07 to 11 |
| running exported models | `ort` (ONNX Runtime), `tract` | 14 |
| tokenizers | `tokenizers` (the library behind Hugging Face's fast tokenizers) | 03 |
| classic machine learning | `linfa` | 04, 08 |
| data frames | `polars` | all |
| Python bindings | `pyo3`, `maturin`, `numpy` | 02 |
| parallel loops | `rayon` | 13 |
| benchmarking | `criterion` | 13 |
| model files | `safetensors`, `serde` | 14 |

**Where to go next**
- Use this classifier as a tool in the agent from Days 71 to 80, or as a filter in the RAG pipeline from Days 86 to 92.
- Replace the hand-written model with `candle` and compare results with lesson 12's method.
- Use `rayon` to train on batches in parallel and measure it with lesson 13's method.
- Read about attention and transformers; every part (matrix multiply, softmax, masks, embeddings) is something you've already built.

## Code in `main.rs`
- The pipeline from lessons 03, 10 and 11 in one file: `Vocab`, `pad_or_truncate`, `Model`, and `Classifier`, which joins the vocabulary and the model.
- `Classifier::train`, `predict` and `accuracy`.
- `save()` writes the text format above; `load()` reads it back and returns an error for a wrong header, a bad number or a wrong vector length.
- `main` trains, saves to a temporary file, loads it, checks the loaded model is identical, and classifies new sentences.

## Exercise
1. Write `save()` and `load()`, and a test that a loaded model makes exactly the same predictions as the original.
2. Make `load` reject a file whose vocabulary doesn't start with `<pad>` and `<unk>`, with a clear message.
3. Add five new training sentences of your own, retrain, and check test accuracy doesn't drop.

## Run it
```bash
cd ai/ai14
rustc --edition 2021 --test main.rs -o /tmp/ai14_test && /tmp/ai14_test
rustc --edition 2021 -O main.rs -o /tmp/ai14 && /tmp/ai14
```
