# AI 05: A Neuron

**Goal:** build the smallest piece of a neural network, a single artificial neuron, and teach it simple yes/no rules from examples.

## Words to know
- **Neuron:** a tiny function: multiply each input by a weight, add them up, add a bias, then decide.
- **Weighted sum:** `w1·x1 + w2·x2 + ... + b`. It's a dot product (lesson 01) plus the bias.
- **Activation:** the "decide" step applied to the weighted sum. Here: the **step** function, 1 if the sum is above 0, else 0. Lesson 06 covers smoother ones.
- **Perceptron:** a single neuron with a step activation, trained with the rule below. One of the oldest learning algorithms (1950s).
- **Epoch:** one pass through all the training examples.
- **Learning rate:** how big each correction is.

## Theory
```text
 x1 ──(w1)──┐
            ├──► sum = w1·x1 + w2·x2 + b ──► step(sum) ──► 0 or 1
 x2 ──(w2)──┘
```

**What the weights mean.** A big positive weight says "this input pushes towards yes"; negative pushes towards no; near zero means it barely matters. The bias shifts how easily the neuron says yes. In lesson 04 the word weights and bias played exactly this role; a neuron just learns them in a different way.

**The perceptron learning rule.** Start with all weights at 0. For each example:
1. predict,
2. `error = target - prediction` (it's -1, 0 or +1),
3. if the error isn't 0, nudge each weight: `w_i += learning_rate × error × x_i`, and the bias: `b += learning_rate × error`.

Repeat for several epochs until an epoch makes no mistakes. If the rule has a right answer, the perceptron is guaranteed to find it.

**What one neuron can't do.** A neuron draws one straight line through the input space: yes on one side, no on the other. AND and OR can be split by one line. **XOR** (true when exactly one input is true) can't: the yes points sit on opposite corners. No weights work, so training never settles. This limit is why networks have **layers** of neurons; lesson 09 solves XOR with a small network.

```text
 AND            OR             XOR
 x2             x2             x2
 1 | 0  1       1 | 1  1       1 | 1  0
 0 | 0  0       0 | 0  1       0 | 0  1
   +-----x1       +-----x1       +-----x1
     0  1           0  1           0  1
```

## Code in `main.rs`
- `Neuron { weights, bias }` with `weighted_sum` and `predict`.
- `train(examples, learning_rate, max_epochs)` runs the perceptron rule and returns the trained neuron plus whether it converged.
- `main` trains AND, OR and XOR and prints the weights it found.

## Exercise
Write `train` so it stops early after an epoch with no mistakes and reports `converged = true`. Then train a neuron on NAND (the opposite of AND) and check its weights come out negative.

## Run it
```bash
cd ai/ai05
rustc --edition 2021 --test main.rs -o /tmp/ai05_test && /tmp/ai05_test
rustc --edition 2021 main.rs -o /tmp/ai05 && /tmp/ai05
```
