# AI 07: Tensors and Matrix Multiplication

**Goal:** build a small matrix type and matrix multiplication, the operation that does most of the work inside every neural network.

## Words to know
- **Matrix:** a grid of numbers with `rows × cols` entries.
- **Tensor:** the general name for a grid of numbers with any number of dimensions: a single number (0-D), a vector (1-D), a matrix (2-D), a stack of matrices (3-D) and so on.
- **Shape:** the size of each dimension, such as `(2, 3)` for 2 rows and 3 columns.
- **Row-major:** storing a grid in one flat list, row after row. Entry `(r, c)` is at index `r × cols + c`.
- **Transpose:** swap rows and columns.
- **Broadcasting:** adding one row (such as a bias) to every row of a matrix.

## Theory
**Why matrices?** A layer of neurons is many neurons reading the same inputs. Put each neuron's weights in a column of a matrix `W`, and one multiplication computes every neuron's weighted sum at once. Put several examples in the rows of `X`, and one multiplication handles the whole batch:

```text
   X (batch × inputs)    W (inputs × neurons)     X·W (batch × neurons)
   2 examples, 3 inputs  3 inputs, 2 neurons      2 examples, 2 outputs
   [1 2 3]               [1 0]                    [1·1+2·2+3·3  1·0+2·1+3·0]   [14 2]
   [4 5 6]       ·       [2 1]           =        [4·1+5·2+6·3  4·0+5·1+6·0] = [32 5]
                         [3 0]
```

**The rule.** Entry `(i, j)` of `A·B` is the dot product of row `i` of `A` with column `j` of `B`. This only works when `A`'s column count equals `B`'s row count: `(m × k) · (k × n) = (m × n)`. Most bugs in model code are shape mismatches, so check shapes and return a clear error instead of crashing later.

**Why one flat `Vec`?** A `Vec<Vec<f32>>` scatters each row in a different heap block (Day 009b). One flat `Vec<f32>` keeps everything side by side in memory, which is faster for the CPU to read and is how NumPy, PyTorch and the Rust libraries store tensors too.

**A layer in one line:** `outputs = activation(X · W + b)`, where `b` is a row of biases broadcast to every row.

**Cost.** Multiplying `(m × k)` by `(k × n)` takes `m × k × n` multiply-adds. Doubling every size makes it 8 times slower, which is why lesson 13 measures and speeds up this exact function.

## Code in `main.rs`
- `Matrix { rows, cols, data }` with `new` (checks the data length), `zeros`, `from_rows`, `get`, `set` and `shape`.
- `transpose()`.
- `matmul(&other)` returns `Err(ShapeError)` when the inner sizes differ.
- `add_row(&bias)` broadcasts a bias row, and `map(f)` applies an activation to every entry.
- `main` runs one dense layer: inputs × weights + bias, then ReLU.

## Exercise
Write `matmul(&self, other: &Matrix) -> Result<Matrix, ShapeError>` with three nested loops. Check it on the 2×3 · 3×2 example above, check that multiplying by the identity matrix changes nothing, and check that `(2×3) · (2×3)` gives an error.

## Run it
```bash
cd ai/ai07
rustc --edition 2021 --test main.rs -o /tmp/ai07_test && /tmp/ai07_test
rustc --edition 2021 main.rs -o /tmp/ai07 && /tmp/ai07
```
