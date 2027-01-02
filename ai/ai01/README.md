# AI 01: Why Rust for AI: Numbers, Vectors and the Plan

**Goal:** see what "AI code" actually does with numbers, why Rust is a good fit for part of that work, and what you'll build across this track.

This is the first lesson of the **Rust for AI** track that follows Day 100. You only need Days 1 to 45 (plus the bonus lessons on number limits and stack and heap) to follow it. Every lesson is plain Rust with the standard library only, except lesson 02, which shows real Rust-and-Python code with the PyO3 crate in its own small folder.

## Words to know
- **Model:** a function with adjustable numbers inside it (called **weights** or **parameters**). Training means adjusting those numbers until the function gives useful answers.
- **Vector:** a list of numbers, such as `[0.2, -1.5, 3.0]`. In Rust, a `Vec<f32>` or a slice `&[f32]`.
- **`f32` / `f64`:** 32-bit and 64-bit floating-point numbers. Models usually use `f32`: half the memory, faster, and accurate enough.
- **Dot product:** multiply two vectors item by item and add the results. It's the single most common operation in machine learning.
- **Inference:** running a trained model on new input.

## Theory
**What the computer is really doing.** Under the names (neural networks, embeddings, attention) nearly all the work is: multiply lots of numbers, add them up, apply a simple function, repeat. A small model does millions of multiply-adds per prediction; a large language model does billions. So AI code cares about three things: doing arithmetic fast, using memory carefully, and getting the same answer every time.

**Where Rust fits.**
- **Speed without a garbage collector.** Rust compiles to native code like C and C++, so loops over numbers run at full speed, and there are no pauses while memory is cleaned up.
- **Safety in fast code.** Bounds checks, ownership and the borrow checker catch the memory bugs that are common in hand-written C++ number code. Threads can be added without data races.
- **Easy to ship.** One binary, no Python environment to install. This is why many tokenizers, inference servers and data tools are written in Rust.
- **Works with Python.** Researchers explore in Python; the slow or critical parts are often moved to Rust and called from Python (lesson 02).

Python is still the best place to explore data and try ideas quickly. Rust is a good place for the parts that must be fast, safe and long-running. This track teaches those parts from scratch, so you understand what libraries do for you.

**Floats in practice** (see Day 004b for more):
- Adding many `f32` values loses precision; summing in `f64` is more accurate.
- Never compare floats with `==`; use a tolerance.

## The plan for the track
We'll build one small model from nothing: a **text classifier** that reads a short sentence such as "great food and friendly staff" and says whether it's positive or negative.

| Lesson | You build |
|---|---|
| 01 | vector maths: dot product, length, add, scale |
| 02 | calling Rust from Python with PyO3 |
| 03 | text to tokens: words to numbers |
| 04 | a first classifier by counting word weights |
| 05 | a neuron |
| 06 | activation functions |
| 07 | a matrix type and matrix multiplication |
| 08 | gradient descent: how models learn |
| 09 | a small neural network that learns XOR |
| 10 | batching and padding sentences |
| 11 | embeddings and masked pooling: the full text model |
| 12 | checking Rust's numbers against Python |
| 13 | measuring speed properly |
| 14 | putting it together, saving the model, and the Rust AI ecosystem |

## Code in `main.rs`
- `dot(a, b)` returns `None` when the lengths differ, instead of silently using the shorter one.
- `length(v)`, `add(a, b)` and `scale(v, k)` are the other basic vector operations.
- `cosine(a, b)` tells how similar two vectors' directions are (1 = same, 0 = unrelated, -1 = opposite). You met it in the RAG days (86 to 92); later lessons use it to compare sentences.
- `sum_f32` vs `sum_f64` shows the precision loss of adding many small `f32` values.

## Exercise
Write `dot(a: &[f32], b: &[f32]) -> Option<f32>`. Check `[1, 2, 3] · [4, 5, 6] = 32`, that different lengths give `None`, and that two empty vectors give `Some(0.0)`. Then use it to write `length(v)` as the square root of `v · v`.

## Run it
```bash
cd ai/ai01
rustc --edition 2021 --test main.rs -o /tmp/ai01_test && /tmp/ai01_test
rustc --edition 2021 main.rs -o /tmp/ai01 && /tmp/ai01
```
