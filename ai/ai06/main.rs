// AI 06: Activations
// Smooth, non-linear functions applied to a neuron's sum, with the slopes that
// training needs, written so extreme inputs never produce inf or NaN.

pub fn step(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else {
        0.0
    }
}

/// 1 / (1 + e^-x), computed in a form that never overflows.
pub fn sigmoid(x: f64) -> f64 {
    if x >= 0.0 {
        1.0 / (1.0 + (-x).exp())
    } else {
        let e = x.exp(); // small, safe for large negative x
        e / (1.0 + e)
    }
}

pub fn sigmoid_slope(x: f64) -> f64 {
    let s = sigmoid(x);
    s * (1.0 - s)
}

pub fn tanh(x: f64) -> f64 {
    x.tanh()
}

pub fn tanh_slope(x: f64) -> f64 {
    1.0 - x.tanh().powi(2)
}

pub fn relu(x: f64) -> f64 {
    x.max(0.0)
}

pub fn relu_slope(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else {
        0.0
    }
}

pub fn leaky_relu(x: f64) -> f64 {
    if x > 0.0 {
        x
    } else {
        0.01 * x
    }
}

/// The textbook formula: fine for small scores, overflows for big ones.
pub fn softmax_naive(scores: &[f64]) -> Vec<f64> {
    let exps: Vec<f64> = scores.iter().map(|s| s.exp()).collect();
    let total: f64 = exps.iter().sum();
    exps.iter().map(|e| e / total).collect()
}

/// Exercise: subtract the largest score first, so the biggest exponent is e^0.
pub fn softmax(scores: &[f64]) -> Vec<f64> {
    let max = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let exps: Vec<f64> = scores.iter().map(|s| (s - max).exp()).collect();
    let total: f64 = exps.iter().sum();
    exps.iter().map(|e| e / total).collect()
}

/// Estimate a slope by trying a little to the left and right of x.
pub fn numeric_slope(f: fn(f64) -> f64, x: f64) -> f64 {
    let h = 1e-5;
    (f(x + h) - f(x - h)) / (2.0 * h)
}

fn main() {
    println!(
        "{:>6} {:>6} {:>8} {:>8} {:>6} {:>8}",
        "x", "step", "sigmoid", "tanh", "relu", "leaky"
    );
    for x in [-3.0, -1.0, 0.0, 0.5, 2.0] {
        println!(
            "{x:>6.1} {:>6.1} {:>8.3} {:>8.3} {:>6.1} {:>8.3}",
            step(x),
            sigmoid(x),
            tanh(x),
            relu(x),
            leaky_relu(x)
        );
    }

    let scores = [2.0, 1.0, 0.1];
    println!("softmax{scores:?} = {:.2?}", softmax(&scores));
    println!(
        "naive softmax[1000, 1000] = {:?}",
        softmax_naive(&[1000.0, 1000.0])
    );
    println!(
        "stable softmax[1000, 1000] = {:?}",
        softmax(&[1000.0, 1000.0])
    );
    println!(
        "sigmoid(-1000) = {}, sigmoid(1000) = {}",
        sigmoid(-1000.0),
        sigmoid(1000.0)
    );
    println!(
        "slope of sigmoid at 0: formula {:.4}, estimate {:.4}",
        sigmoid_slope(0.0),
        numeric_slope(sigmoid, 0.0)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn known_values() {
        assert_eq!(sigmoid(0.0), 0.5);
        assert!(close(sigmoid(2.0) + sigmoid(-2.0), 1.0));
        assert_eq!(relu(-3.0), 0.0);
        assert_eq!(relu(3.0), 3.0);
        assert_eq!(leaky_relu(-1.0), -0.01);
        assert_eq!(tanh(0.0), 0.0);
    }

    #[test]
    fn extreme_inputs_stay_finite() {
        for x in [-1000.0, -50.0, 50.0, 1000.0] {
            assert!(sigmoid(x).is_finite());
        }
        assert_eq!(sigmoid(-1000.0), 0.0);
        assert_eq!(sigmoid(1000.0), 1.0);
        assert!(softmax_naive(&[1000.0, 1000.0])[0].is_nan());
        assert_eq!(softmax(&[1000.0, 1000.0]), vec![0.5, 0.5]);
    }

    #[test]
    fn softmax_properties() {
        let p = softmax(&[2.0, 1.0, 0.1]);
        assert!(close(p.iter().sum(), 1.0));
        assert!(p[0] > p[1] && p[1] > p[2]);
        let shifted = softmax(&[102.0, 101.0, 100.1]);
        for (a, b) in p.iter().zip(&shifted) {
            assert!(close(*a, *b), "adding a constant changes nothing");
        }
    }

    #[test]
    fn slopes_match_numeric_estimates() {
        for x in [-2.0, -0.5, 0.3, 1.7] {
            assert!(close(sigmoid_slope(x), numeric_slope(sigmoid, x)));
            assert!(close(tanh_slope(x), numeric_slope(tanh, x)));
            assert!(close(relu_slope(x), numeric_slope(relu, x)));
        }
        assert_eq!(
            numeric_slope(step, 1.0),
            0.0,
            "step has no slope to learn from"
        );
    }
}
