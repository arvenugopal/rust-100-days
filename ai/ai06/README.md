# AI 06: Activations

**Goal:** know the common activation functions, what each is for, and how to compute them without numbers blowing up.

## Words to know
- **Activation function:** the function a neuron applies to its weighted sum.
- **Non-linear:** not a straight line. Without non-linear activations, stacking layers gains nothing: many straight-line layers still make one straight line.
- **Derivative (slope):** how much the output changes when the input changes a little. Training (lessons 08 and 09) needs it.
- **Probability:** a number from 0 to 1. Several options' probabilities add up to 1.
- **Logit:** a raw score before it's turned into a probability.

## Theory
| Function | Formula | Output range | Used for | Slope |
|---|---|---|---|---|
| step | 1 if x > 0 else 0 | 0 or 1 | the perceptron (lesson 05) | 0 everywhere: useless for learning by slopes |
| sigmoid | 1 / (1 + e^-x) | 0 to 1 | the probability of "yes" | s(x)·(1 - s(x)) |
| tanh | (e^x - e^-x) / (e^x + e^-x) | -1 to 1 | hidden layers in small networks | 1 - tanh(x)² |
| ReLU | max(0, x) | 0 and up | hidden layers in most modern networks | 1 if x > 0 else 0 |
| leaky ReLU | x if x > 0 else 0.01·x | any | like ReLU, but never fully "dead" | 1 or 0.01 |
| softmax | e^xi / Σ e^xj | each 0 to 1, all add to 1 | choosing one of several classes | (used with cross-entropy, lesson 11) |

**Why smooth functions?** Learning works by asking "if I change this weight a little, does the error go down?". The step function is flat everywhere, so the answer is always "no change", and nothing is learned. Sigmoid, tanh and ReLU have useful slopes.

**Sigmoid turns a score into a probability.** A score of 0 becomes 0.5 ("not sure"), large positive scores approach 1, large negative approach 0. The word-weight score from lesson 04 can be passed through sigmoid to get "87% positive".

**Softmax does the same for several classes.** Scores `[2.0, 1.0, 0.1]` become about `[0.66, 0.24, 0.10]`.

**Numerical stability.** Computers can't store huge numbers: `e^1000` is infinity in `f64`, and `∞ / ∞` is `NaN`. Two tricks:
- **Softmax:** subtract the largest score from every score first. The answer is mathematically identical, and the largest value becomes `e^0 = 1`, so nothing overflows.
- **Sigmoid:** for negative `x`, use the equivalent form `e^x / (1 + e^x)`, so `e^-x` is never computed for a large `-x`.

Always test with extreme inputs such as ±1000; a `NaN` in one place spreads to everything it touches.

## Code in `main.rs`
Every function above, the slopes used in later lessons, a stable `softmax`, a deliberately naive `softmax_naive` to show the overflow, and `numeric_slope(f, x)`, which estimates a slope by trying `x + h` and `x - h`. Tests use it to check each hand-written slope.

## Exercise
Write `softmax(scores: &[f64]) -> Vec<f64>` using the subtract-the-max trick. Check that the results add to 1, that `[1000.0, 1000.0]` gives `[0.5, 0.5]` and not `NaN`, and that adding the same number to every score doesn't change the result.

## Run it
```bash
cd ai/ai06
rustc --edition 2021 --test main.rs -o /tmp/ai06_test && /tmp/ai06_test
rustc --edition 2021 main.rs -o /tmp/ai06 && /tmp/ai06
```
