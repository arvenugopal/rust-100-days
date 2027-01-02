// AI 05: A Neuron
// Weighted sum of the inputs plus a bias, then a step: 1 above zero, else 0.
// The perceptron rule nudges the weights after every wrong answer.

#[derive(Debug, Clone, PartialEq)]
pub struct Neuron {
    pub weights: Vec<f64>,
    pub bias: f64,
}

pub fn step(x: f64) -> u8 {
    u8::from(x > 0.0)
}

impl Neuron {
    pub fn new(inputs: usize) -> Neuron {
        Neuron {
            weights: vec![0.0; inputs],
            bias: 0.0,
        }
    }

    pub fn weighted_sum(&self, inputs: &[f64]) -> f64 {
        assert_eq!(inputs.len(), self.weights.len(), "one weight per input");
        self.weights
            .iter()
            .zip(inputs)
            .map(|(w, x)| w * x)
            .sum::<f64>()
            + self.bias
    }

    pub fn predict(&self, inputs: &[f64]) -> u8 {
        step(self.weighted_sum(inputs))
    }
}

/// Exercise: perceptron training. Returns the neuron and whether an epoch
/// finished with no mistakes.
pub fn train(examples: &[(Vec<f64>, u8)], learning_rate: f64, max_epochs: usize) -> (Neuron, bool) {
    let inputs = examples.first().map_or(0, |(x, _)| x.len());
    let mut neuron = Neuron::new(inputs);
    for _ in 0..max_epochs {
        let mut mistakes = 0;
        for (x, target) in examples {
            let error = f64::from(*target) - f64::from(neuron.predict(x));
            if error != 0.0 {
                mistakes += 1;
                for (w, xi) in neuron.weights.iter_mut().zip(x) {
                    *w += learning_rate * error * xi;
                }
                neuron.bias += learning_rate * error;
            }
        }
        if mistakes == 0 {
            return (neuron, true);
        }
    }
    (neuron, false)
}

/// A yes/no rule on two inputs, such as AND.
pub type Rule = fn(bool, bool) -> bool;

/// The four rows of a two-input truth table, labelled by `rule`.
pub fn truth_table(rule: Rule) -> Vec<(Vec<f64>, u8)> {
    let mut rows = Vec::new();
    for a in [false, true] {
        for b in [false, true] {
            rows.push((
                vec![f64::from(u8::from(a)), f64::from(u8::from(b))],
                u8::from(rule(a, b)),
            ));
        }
    }
    rows
}

pub fn accuracy(neuron: &Neuron, examples: &[(Vec<f64>, u8)]) -> f64 {
    let right = examples
        .iter()
        .filter(|(x, t)| neuron.predict(x) == *t)
        .count();
    right as f64 / examples.len() as f64
}

fn main() {
    let rules: [(&str, Rule); 4] = [
        ("AND", |a, b| a && b),
        ("OR", |a, b| a || b),
        ("NAND", |a, b| !(a && b)),
        ("XOR", |a, b| a != b),
    ];
    for (name, rule) in rules {
        let data = truth_table(rule);
        let (neuron, converged) = train(&data, 0.1, 100);
        println!(
            "{name:<4} converged {converged:<5} weights {:.1?} bias {:.1} accuracy {:.0}%",
            neuron.weights,
            neuron.bias,
            100.0 * accuracy(&neuron, &data)
        );
    }
    println!("XOR can't be split by one straight line, so one neuron never gets all four right.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weighted_sum_and_step() {
        let n = Neuron {
            weights: vec![2.0, -1.0],
            bias: 0.5,
        };
        assert_eq!(n.weighted_sum(&[1.0, 1.0]), 1.5);
        assert_eq!(n.predict(&[1.0, 1.0]), 1);
        assert_eq!(n.predict(&[0.0, 1.0]), 0);
        assert_eq!(step(0.0), 0);
    }

    #[test]
    fn learns_and_and_or() {
        for rule in [(|a, b| a && b) as Rule, |a, b| a || b] {
            let data = truth_table(rule);
            let (n, converged) = train(&data, 0.1, 100);
            assert!(converged);
            assert_eq!(accuracy(&n, &data), 1.0);
        }
    }

    #[test]
    fn nand_has_negative_weights() {
        let (n, converged) = train(&truth_table(|a, b| !(a && b)), 0.1, 100);
        assert!(converged);
        assert!(n.weights.iter().all(|&w| w < 0.0));
        assert!(n.bias > 0.0);
    }

    #[test]
    fn one_neuron_cannot_learn_xor() {
        let data = truth_table(|a, b| a != b);
        let (n, converged) = train(&data, 0.1, 1000);
        assert!(!converged);
        assert!(accuracy(&n, &data) < 1.0);
    }
}
