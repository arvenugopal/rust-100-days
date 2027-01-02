// AI 08: Gradient Descent
// Measure the error (loss), work out which way each weight should move
// (gradient), step a little downhill, repeat.

/// Points near y = 2x + 1, with small fixed "noise".
pub const DATA: [(f64, f64); 8] = [
    (-2.0, -3.1),
    (-1.0, -0.9),
    (0.0, 1.1),
    (0.5, 1.9),
    (1.0, 3.05),
    (1.5, 4.0),
    (2.0, 4.9),
    (3.0, 7.1),
];

/// Mean squared error of the line w·x + b on the data.
pub fn loss(w: f64, b: f64, data: &[(f64, f64)]) -> f64 {
    let total: f64 = data.iter().map(|(x, y)| (w * x + b - y).powi(2)).sum();
    total / data.len() as f64
}

/// Exercise: the hand-derived slopes (dL/dw, dL/db), averaged over the data.
pub fn gradients(w: f64, b: f64, data: &[(f64, f64)]) -> (f64, f64) {
    let n = data.len() as f64;
    let mut dw = 0.0;
    let mut db = 0.0;
    for (x, y) in data {
        let error = w * x + b - y;
        dw += 2.0 * error * x;
        db += 2.0 * error;
    }
    (dw / n, db / n)
}

/// Estimate the same slopes by nudging each weight a tiny amount.
pub fn numeric_gradients(w: f64, b: f64, data: &[(f64, f64)]) -> (f64, f64) {
    let h = 1e-6;
    let dw = (loss(w + h, b, data) - loss(w - h, b, data)) / (2.0 * h);
    let db = (loss(w, b + h, data) - loss(w, b - h, data)) / (2.0 * h);
    (dw, db)
}

pub struct Trained {
    pub w: f64,
    pub b: f64,
    pub losses: Vec<f64>, // loss after each epoch
}

pub fn train(data: &[(f64, f64)], learning_rate: f64, epochs: usize) -> Trained {
    let (mut w, mut b) = (0.0, 0.0);
    let mut losses = Vec::with_capacity(epochs);
    for _ in 0..epochs {
        let (dw, db) = gradients(w, b, data);
        w -= learning_rate * dw;
        b -= learning_rate * db;
        losses.push(loss(w, b, data));
    }
    Trained { w, b, losses }
}

fn main() {
    println!(
        "loss before training (w=0, b=0): {:.3}",
        loss(0.0, 0.0, &DATA)
    );
    let (g, n) = (
        gradients(0.5, 0.5, &DATA),
        numeric_gradients(0.5, 0.5, &DATA),
    );
    println!("gradient check at (0.5, 0.5): formula {g:.4?}, numeric {n:.4?}");

    let model = train(&DATA, 0.05, 200);
    for epoch in [1, 5, 20, 50, 200] {
        println!("epoch {epoch:>3}: loss {:.4}", model.losses[epoch - 1]);
    }
    println!(
        "learned w = {:.3}, b = {:.3} (the data came from about 2 and 1)",
        model.w, model.b
    );
    println!("prediction for x = 10: {:.2}", model.w * 10.0 + model.b);

    for lr in [0.001, 0.05, 0.5] {
        let last = *train(&DATA, lr, 200).losses.last().unwrap();
        println!("learning rate {lr:<5} -> final loss {last:.4e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perfect_line_has_zero_loss() {
        let exact: Vec<(f64, f64)> = (0..5).map(|i| (i as f64, 2.0 * i as f64 + 1.0)).collect();
        assert_eq!(loss(2.0, 1.0, &exact), 0.0);
        assert_eq!(gradients(2.0, 1.0, &exact), (0.0, 0.0));
    }

    #[test]
    fn gradient_matches_numeric_estimate() {
        for (w, b) in [(0.0, 0.0), (0.5, -1.0), (3.0, 2.0)] {
            let (a, n) = (gradients(w, b, &DATA), numeric_gradients(w, b, &DATA));
            assert!((a.0 - n.0).abs() < 1e-4 && (a.1 - n.1).abs() < 1e-4);
        }
    }

    #[test]
    fn learns_the_line() {
        let m = train(&DATA, 0.05, 500);
        assert!((m.w - 2.0).abs() < 0.1, "w = {}", m.w);
        assert!((m.b - 1.0).abs() < 0.1, "b = {}", m.b);
    }

    #[test]
    fn loss_goes_down_with_a_good_learning_rate() {
        let m = train(&DATA, 0.05, 100);
        assert!(m.losses.windows(2).all(|pair| pair[1] <= pair[0] + 1e-12));
    }

    #[test]
    fn too_large_a_learning_rate_diverges() {
        let m = train(&DATA, 0.5, 100);
        let last = *m.losses.last().unwrap();
        assert!(last > m.losses[0] || !last.is_finite());
    }
}
