# AI 09: A Neural Network in Rust

**Goal:** build a small neural network with one hidden layer, train it with backpropagation, and watch it learn XOR, the rule a single neuron couldn't learn in lesson 05.

## Words to know
- **Layer:** a group of neurons that all read the same inputs.
- **Hidden layer:** a layer between the inputs and the output. Its neurons learn useful in-between features nobody told them about.
- **Forward pass:** compute the output from the inputs, layer by layer.
- **Backpropagation (backprop):** compute every weight's gradient by applying the chain rule backwards, from the output to the inputs.
- **Binary cross-entropy (log loss):** the usual loss for yes/no outputs. It's small when the model gives the right answer a high probability, and very large when it's confidently wrong.
- **Initialisation:** the starting weights. They must be small and *different* from each other.

## Theory
**The network.**

```text
 x1 ─┐        ┌─ h1 ─┐
     ├─(W1,b1)┼─ h2 ─┼─(w2,b2)─► sigmoid ─► p = chance the answer is 1
 x2 ─┘        ├─ h3 ─┤
              └─ h4 ─┘
          hidden = tanh(W1·x + b1)      output = sigmoid(w2·hidden + b2)
```

**Why a hidden layer solves XOR.** Each hidden neuron draws its own straight line. The output neuron then combines those lines, so together they can fence off the two "yes" corners that one line couldn't. This is the core reason deep learning works: layers build complex shapes out of simple pieces. The `tanh` activation matters here; without a non-linear activation the layers would collapse back into one straight line (lesson 06).

**Forward pass** for one example: compute each hidden value `h_j = tanh(Σ W1[j][i]·x_i + b1[j])`, then `p = sigmoid(Σ w2[j]·h_j + b2)`.

**Loss:** `L = -(y·ln p + (1 - y)·ln(1 - p))`. When `y = 1` it's `-ln p`: 0 if `p = 1`, huge if `p` is near 0.

**Backward pass.** Go from the output back to the inputs, reusing each result (this reuse is what makes backprop fast):
1. Output: with sigmoid plus cross-entropy, the slope of the loss with respect to the output neuron's sum simplifies to just `p - y`. Call it `d_out`.
2. Output weights: `dL/dw2[j] = d_out · h_j`, and `dL/db2 = d_out`.
3. Back into the hidden layer: `d_h[j] = d_out · w2[j]`, then through `tanh`: `d_z[j] = d_h[j] · (1 - h_j²)`.
4. Hidden weights: `dL/dW1[j][i] = d_z[j] · x_i`, and `dL/db1[j] = d_z[j]`.

Average the gradients over the examples and take a gradient-descent step (lesson 08).

**Initialisation.** If every weight starts at 0, every hidden neuron computes the same thing, gets the same gradient, and stays identical forever. So start with small **random** values. Rust's standard library has no random number generator, so `main.rs` includes a tiny one (a linear congruential generator) with a fixed seed: every run gives the same numbers, which makes the tests repeatable.

**Trust, but check.** A gradient check (nudge one weight, compare with backprop's answer) catches almost every backprop bug. The tests check every weight.

## Code in `main.rs`
- `Rng` is a small seeded random number generator.
- `Network::new(hidden, rng)` creates random small weights.
- `forward(x)` returns the hidden values and the output probability.
- `gradients(data)` runs forward and backward over all examples and returns the loss and every gradient.
- `train(data, learning_rate, epochs)` repeats gradient steps.

## Exercise
Write the backward pass inside `gradients`, following steps 1 to 4 above. Then run the gradient-check test. Afterwards, try `hidden = 1`: one hidden neuron is still one straight line, so XOR should fail again.

## Run it
```bash
cd ai/ai09
rustc --edition 2021 --test main.rs -o /tmp/ai09_test && /tmp/ai09_test
rustc --edition 2021 main.rs -o /tmp/ai09 && /tmp/ai09
```
