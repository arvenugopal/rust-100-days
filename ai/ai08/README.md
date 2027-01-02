# AI 08: Gradient Descent

**Goal:** understand how a model learns: measure how wrong it is, work out which way to nudge each weight, nudge a little, repeat. Every neural network is trained this way.

## Words to know
- **Loss:** one number saying how wrong the model is on the data. Lower is better.
- **Mean squared error (MSE):** the average of `(prediction - truth)²`. Squaring makes every error positive and punishes big misses more.
- **Gradient:** the slope of the loss for each weight: "if this weight goes up a little, how much does the loss go up?".
- **Gradient descent:** repeatedly move each weight a small step *against* its gradient, i.e. downhill.
- **Learning rate:** the size of that step.
- **Converge / diverge:** settle on good weights / fly off to infinity.

## Theory
**The task.** We have points that lie roughly on a line, `y ≈ 2x + 1`, and we want the computer to find the 2 and the 1 on its own. The model is `prediction = w·x + b`, starting from `w = 0, b = 0`.

**Picture it.** Imagine the loss as a valley, with `w` and `b` as your position. You're blindfolded, but you can feel which way the ground slopes under your feet. Take a small step downhill, feel again, step again. Eventually you reach the bottom, where the loss is smallest.

**The slopes, worked out by hand.** For one point, the error is `e = w·x + b - y` and the loss is `e²`. Using the chain rule from school calculus:

```text
d(loss)/dw = 2·e·x        d(loss)/db = 2·e
```

Average these over all points to get the gradient. Then update:

```text
w = w - learning_rate × d(loss)/dw
b = b - learning_rate × d(loss)/db
```

**Choosing the learning rate.**
- Too small: training takes forever.
- Too large: each step overshoots the bottom of the valley, lands higher on the other side, and the loss grows until it becomes infinity or `NaN`. The tests show this.
- Start around 0.01 to 0.1 for small problems like this, and watch the loss. It should go down steadily.

**Check your gradient.** Hand-derived gradients are easy to get wrong. Compare them with a **numeric** estimate: nudge `w` by a tiny `h` and measure how the loss changes, `(loss(w+h) - loss(w-h)) / 2h`. If the two disagree, the formula is wrong. This is called a **gradient check**, and the tests do it.

**Where this goes.** A neural network has thousands or billions of weights instead of two, and the chain rule is applied layer by layer to get every gradient (**backpropagation**, lesson 09). Libraries compute the gradients automatically ("autograd"), but the update rule is exactly this one.

## Code in `main.rs`
- `DATA` is a set of points near `y = 2x + 1` (fixed, slightly noisy, no random numbers needed).
- `loss(w, b, data)` computes MSE.
- `gradients(w, b, data)` returns the hand-derived `(dL/dw, dL/db)`.
- `numeric_gradients` estimates the same numbers by nudging.
- `train(data, learning_rate, epochs)` runs gradient descent and records the loss after each epoch.

## Exercise
Write `gradients(w: f64, b: f64, data: &[(f64, f64)]) -> (f64, f64)`. Check it against `numeric_gradients` at a few points. Then train with learning rates 0.001, 0.05 and 0.5 for 200 epochs and compare the final losses.

## Run it
```bash
cd ai/ai08
rustc --edition 2021 --test main.rs -o /tmp/ai08_test && /tmp/ai08_test
rustc --edition 2021 main.rs -o /tmp/ai08 && /tmp/ai08
```
