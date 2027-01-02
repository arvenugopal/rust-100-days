# AI 12: Checking Against Python

**Goal:** prove your Rust maths gives the same numbers as an independent implementation, because a model with a tiny bug still runs; it just gives quietly wrong answers.

## Words to know
- **Reference implementation:** a second, trusted version of the same calculation, often in Python with NumPy or PyTorch.
- **Tolerance:** how close two floating-point numbers must be to count as equal.
- **Relative tolerance:** closeness as a fraction of the size of the numbers (1e-9 = agree to about 9 significant digits).
- **Absolute tolerance:** a fixed allowance, needed for numbers near zero, where "relative" breaks down.
- **Golden file:** saved known-good outputs that future runs are compared with.

## Theory
**Why check at all?** Most bugs in numeric code don't crash: a missing `/ n`, a transposed matrix, a sign error in a gradient. Training still runs and the loss may still go down, just less well. Comparing every function with an independent version catches these early and cheaply.

**Never compare floats with `==`.** The same formula written in two languages can differ in the last bit, because of the order of additions or the maths library. Use both tolerances, the rule Python's `math.isclose` uses:

```text
close if |a - b| <= max(rel_tol × max(|a|, |b|), abs_tol)
```

**Choosing the tolerance.**
- `f64` against `f64`, same formula: `rel_tol = 1e-9` or tighter.
- `f32` against `f64` (models usually run in `f32`): about `1e-6`, since `f32` only keeps about 7 significant digits.
- After training for many steps, small differences grow; compare final accuracy or loss with a looser tolerance rather than every weight.
- Don't just loosen the tolerance until the test passes. First find out *why* the numbers differ.

**How the two sides talk.** The simplest bridge (lesson 02, method 1): Rust prints plain text, Python reads it. Each line is one record, with fields separated by `|`:

```text
sigmoid|0.7|0.6681877721681662
matmul|2 3 2|1 2 3 4 5 6|0.5 -1 2 0.25 -0.75 3|<six results>
```

Rust's `Display` for `f64` prints the shortest text that reads back to exactly the same number, so no precision is lost in the file.

**In real projects** the same idea scales up: save inputs and outputs from a PyTorch model to files, load them in Rust, and assert they match with `np.allclose`-style tolerances. Check small pieces (one layer) before whole models, so a mismatch points at the broken part.

## Code
- `main.rs` holds the functions from earlier lessons (`sigmoid`, `softmax`, `matmul`, `masked_mean`, binary cross-entropy, line gradients) and prints 14 records covering ordinary and extreme inputs.
- `check.py` (Python standard library only) recomputes every record independently, compares each value with `math.isclose`, prints any mismatch with its line number, and exits with status 1 if anything differs. CI runs it on every push.
- `is_close` in Rust uses the same rule as Python, and the tests show that an `f32` result fails a strict tolerance but passes `1e-6`.

## Exercise
1. Break something on purpose: remove the `/ n` in `line_gradients`, rebuild, and run the check. Read the mismatch report.
2. Add a record type for `tanh` on both sides (Rust record in `all_records`, Python branch in `expected`), and make the check pass.

## Run it
```bash
cd ai/ai12
rustc --edition 2021 --test main.rs -o /tmp/ai12_test && /tmp/ai12_test
rustc --edition 2021 main.rs -o /tmp/ai12 && /tmp/ai12 | python3 check.py
```
