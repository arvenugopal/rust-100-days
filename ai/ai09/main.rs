// AI 09: A Neural Network in Rust
// Inputs -> hidden layer (tanh) -> one output (sigmoid), trained with
// backpropagation and gradient descent to learn XOR.

pub const XOR: [([f64; 2], f64); 4] = [
    ([0.0, 0.0], 0.0),
    ([0.0, 1.0], 1.0),
    ([1.0, 0.0], 1.0),
    ([1.0, 1.0], 0.0),
];

/// A tiny seeded random number generator (linear congruential), so every run
/// starts from the same weights. Real projects use the `rand` crate.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    /// A number in [-1, 1).
    pub fn next_f64(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64 / (1u64 << 53) as f64) * 2.0 - 1.0
    }
}

pub fn sigmoid(x: f64) -> f64 {
    if x >= 0.0 {
        1.0 / (1.0 + (-x).exp())
    } else {
        let e = x.exp();
        e / (1.0 + e)
    }
}

#[derive(Clone, Debug)]
pub struct Network {
    pub w1: Vec<[f64; 2]>, // one row of input weights per hidden neuron
    pub b1: Vec<f64>,
    pub w2: Vec<f64>, // one weight per hidden neuron
    pub b2: f64,
}

/// Gradients with the same shape as the network.
pub struct Grads {
    pub w1: Vec<[f64; 2]>,
    pub b1: Vec<f64>,
    pub w2: Vec<f64>,
    pub b2: f64,
}

impl Network {
    pub fn new(hidden: usize, rng: &mut Rng) -> Network {
        Network {
            w1: (0..hidden)
                .map(|_| [rng.next_f64(), rng.next_f64()])
                .collect(),
            b1: (0..hidden).map(|_| rng.next_f64() * 0.1).collect(),
            w2: (0..hidden).map(|_| rng.next_f64()).collect(),
            b2: 0.0,
        }
    }

    /// Hidden values and the output probability for one input.
    pub fn forward(&self, x: &[f64; 2]) -> (Vec<f64>, f64) {
        let hidden: Vec<f64> = self
            .w1
            .iter()
            .zip(&self.b1)
            .map(|(w, b)| (w[0] * x[0] + w[1] * x[1] + b).tanh())
            .collect();
        let sum: f64 = hidden.iter().zip(&self.w2).map(|(h, w)| h * w).sum::<f64>() + self.b2;
        (hidden, sigmoid(sum))
    }

    pub fn predict(&self, x: &[f64; 2]) -> f64 {
        self.forward(x).1
    }

    /// Average binary cross-entropy over the data.
    pub fn loss(&self, data: &[([f64; 2], f64)]) -> f64 {
        let eps = 1e-12; // keeps ln away from ln(0)
        let total: f64 = data
            .iter()
            .map(|(x, y)| {
                let p = self.predict(x).clamp(eps, 1.0 - eps);
                -(y * p.ln() + (1.0 - y) * (1.0 - p).ln())
            })
            .sum();
        total / data.len() as f64
    }

    /// Exercise: forward and backward over all examples; averaged gradients.
    pub fn gradients(&self, data: &[([f64; 2], f64)]) -> Grads {
        let h = self.w2.len();
        let mut g = Grads {
            w1: vec![[0.0; 2]; h],
            b1: vec![0.0; h],
            w2: vec![0.0; h],
            b2: 0.0,
        };
        for (x, y) in data {
            let (hidden, p) = self.forward(x);
            let d_out = p - y; // sigmoid + cross-entropy simplify to this
            for j in 0..h {
                g.w2[j] += d_out * hidden[j];
                let d_z = d_out * self.w2[j] * (1.0 - hidden[j] * hidden[j]); // through tanh
                g.w1[j][0] += d_z * x[0];
                g.w1[j][1] += d_z * x[1];
                g.b1[j] += d_z;
            }
            g.b2 += d_out;
        }
        let n = data.len() as f64;
        for j in 0..h {
            g.w1[j][0] /= n;
            g.w1[j][1] /= n;
            g.b1[j] /= n;
            g.w2[j] /= n;
        }
        g.b2 /= n;
        g
    }

    pub fn step(&mut self, g: &Grads, learning_rate: f64) {
        for j in 0..self.w2.len() {
            self.w1[j][0] -= learning_rate * g.w1[j][0];
            self.w1[j][1] -= learning_rate * g.w1[j][1];
            self.b1[j] -= learning_rate * g.b1[j];
            self.w2[j] -= learning_rate * g.w2[j];
        }
        self.b2 -= learning_rate * g.b2;
    }
}

/// Train from a fixed seed; returns the network and the loss every 1,000 epochs.
pub fn train(hidden: usize, seed: u64, learning_rate: f64, epochs: usize) -> (Network, Vec<f64>) {
    let mut rng = Rng::new(seed);
    let mut net = Network::new(hidden, &mut rng);
    let mut history = Vec::new();
    for epoch in 0..epochs {
        let g = net.gradients(&XOR);
        net.step(&g, learning_rate);
        if epoch % 1000 == 0 {
            history.push(net.loss(&XOR));
        }
    }
    (net, history)
}

fn main() {
    let (net, history) = train(4, 42, 0.5, 5000);
    for (i, l) in history.iter().enumerate() {
        println!("epoch {:>4}: loss {l:.4}", i * 1000);
    }
    println!("final loss {:.4}", net.loss(&XOR));
    for (x, y) in XOR {
        println!("{x:?} -> {:.3} (want {y})", net.predict(&x));
    }

    let (one, _) = train(1, 42, 0.5, 5000);
    let right = XOR
        .iter()
        .filter(|(x, y)| (one.predict(x) > 0.5) == (*y > 0.5))
        .count();
    println!("with only 1 hidden neuron: {right} of 4 right");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_repeatable_and_in_range() {
        let (mut a, mut b) = (Rng::new(7), Rng::new(7));
        for _ in 0..100 {
            let x = a.next_f64();
            assert_eq!(x, b.next_f64());
            assert!((-1.0..1.0).contains(&x));
        }
    }

    #[test]
    fn backprop_matches_numeric_gradients() {
        let net = Network::new(3, &mut Rng::new(3));
        let g = net.gradients(&XOR);
        let h = 1e-6;
        let numeric = |change: &dyn Fn(&mut Network, f64)| {
            let (mut up, mut down) = (net.clone(), net.clone());
            change(&mut up, h);
            change(&mut down, -h);
            (up.loss(&XOR) - down.loss(&XOR)) / (2.0 * h)
        };
        for j in 0..3 {
            for i in 0..2 {
                let n = numeric(&|m: &mut Network, d| m.w1[j][i] += d);
                assert!((g.w1[j][i] - n).abs() < 1e-6, "w1[{j}][{i}]");
            }
            assert!((g.b1[j] - numeric(&|m: &mut Network, d| m.b1[j] += d)).abs() < 1e-6);
            assert!((g.w2[j] - numeric(&|m: &mut Network, d| m.w2[j] += d)).abs() < 1e-6);
        }
        assert!((g.b2 - numeric(&|m: &mut Network, d| m.b2 += d)).abs() < 1e-6);
    }

    #[test]
    fn learns_xor() {
        let (net, history) = train(4, 42, 0.5, 5000);
        assert!(history.last().unwrap() < &history[0]);
        assert!(net.loss(&XOR) < 0.05);
        for (x, y) in XOR {
            assert_eq!(net.predict(&x) > 0.5, y > 0.5, "{x:?}");
        }
    }

    #[test]
    fn one_hidden_neuron_is_not_enough() {
        let (net, _) = train(1, 42, 0.5, 5000);
        let right = XOR
            .iter()
            .filter(|(x, y)| (net.predict(x) > 0.5) == (*y > 0.5))
            .count();
        assert!(right < 4);
    }
}
