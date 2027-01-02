// AI 12: Checking Against Python
// Compute reference results in Rust and print them as plain text records.
// check.py (Python standard library only) recomputes each one and compares.
//
//   rustc --edition 2021 main.rs -o /tmp/ai12 && /tmp/ai12 | python3 check.py

pub fn sigmoid(x: f64) -> f64 {
    if x >= 0.0 {
        1.0 / (1.0 + (-x).exp())
    } else {
        let e = x.exp();
        e / (1.0 + e)
    }
}

pub fn softmax(scores: &[f64]) -> Vec<f64> {
    let max = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let exps: Vec<f64> = scores.iter().map(|s| (s - max).exp()).collect();
    let total: f64 = exps.iter().sum();
    exps.iter().map(|e| e / total).collect()
}

/// (m x k) · (k x n), both row-major.
pub fn matmul(a: &[f64], b: &[f64], m: usize, k: usize, n: usize) -> Vec<f64> {
    let mut out = vec![0.0; m * n];
    for i in 0..m {
        for j in 0..n {
            out[i * n + j] = (0..k).map(|t| a[i * k + t] * b[t * n + j]).sum();
        }
    }
    out
}

/// Average the rows (each `dim` long) whose mask is 1.
pub fn masked_mean(flat: &[f64], dim: usize, mask: &[u8]) -> Vec<f64> {
    let mut out = vec![0.0; dim];
    let mut count = 0.0;
    for (row, &m) in flat.chunks(dim).zip(mask) {
        if m == 1 {
            for (o, x) in out.iter_mut().zip(row) {
                *o += x;
            }
            count += 1.0;
        }
    }
    if count > 0.0 {
        out.iter_mut().for_each(|o| *o /= count);
    }
    out
}

pub fn bce(p: f64, y: f64) -> f64 {
    -(y * p.ln() + (1.0 - y) * (1.0 - p).ln())
}

/// Mean-squared-error gradient for the line w·x + b (lesson 08).
pub fn line_gradients(w: f64, b: f64, points: &[(f64, f64)]) -> (f64, f64) {
    let n = points.len() as f64;
    let (mut dw, mut db) = (0.0, 0.0);
    for (x, y) in points {
        let e = w * x + b - y;
        dw += 2.0 * e * x;
        db += 2.0 * e;
    }
    (dw / n, db / n)
}

/// Numbers joined by spaces. f64's Display prints the shortest text that
/// reads back to exactly the same number, so nothing is lost on the way.
pub fn nums(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

/// One record: fields joined by `|`.
pub fn record(name: &str, fields: &[String]) -> String {
    let mut parts = vec![name.to_string()];
    parts.extend_from_slice(fields);
    parts.join("|")
}

/// Read a number list back (used by the tests to prove the format round-trips).
pub fn parse_nums(field: &str) -> Vec<f64> {
    field
        .split_whitespace()
        .filter_map(|s| s.parse().ok())
        .collect()
}

/// The same rule as Python's math.isclose.
pub fn is_close(a: f64, b: f64, rel_tol: f64, abs_tol: f64) -> bool {
    (a - b).abs() <= f64::max(rel_tol * f64::max(a.abs(), b.abs()), abs_tol)
}

pub fn all_records() -> Vec<String> {
    let mut out = Vec::new();
    for x in [-30.0, -2.5, 0.0, 0.7, 12.0] {
        out.push(record("sigmoid", &[nums(&[x]), nums(&[sigmoid(x)])]));
    }
    for scores in [
        vec![2.0, 1.0, 0.1],
        vec![1000.0, 999.0],
        vec![-3.0, 0.0, 3.0, 6.0],
    ] {
        out.push(record("softmax", &[nums(&scores), nums(&softmax(&scores))]));
    }
    let a = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let b = [0.5, -1.0, 2.0, 0.25, -0.75, 3.0];
    out.push(record(
        "matmul",
        &[
            nums(&[2.0, 3.0, 2.0]),
            nums(&a),
            nums(&b),
            nums(&matmul(&a, &b, 2, 3, 2)),
        ],
    ));
    let flat = [0.1, 0.2, 0.3, 0.4, 0.0, 0.0];
    let mask = [1u8, 1, 0];
    out.push(record(
        "masked_mean",
        &[
            nums(&[2.0]),
            nums(&flat),
            nums(&mask.map(f64::from)),
            nums(&masked_mean(&flat, 2, &mask)),
        ],
    ));
    for (p, y) in [(0.9, 1.0), (0.2, 1.0), (0.3, 0.0)] {
        out.push(record("bce", &[nums(&[p, y]), nums(&[bce(p, y)])]));
    }
    let points = [(-1.0, -0.9), (0.0, 1.1), (2.0, 4.9), (3.0, 7.1)];
    let (dw, db) = line_gradients(0.5, 0.25, &points);
    let flat_points: Vec<f64> = points.iter().flat_map(|(x, y)| [*x, *y]).collect();
    out.push(record(
        "line_grad",
        &[nums(&[0.5, 0.25]), nums(&flat_points), nums(&[dw, db])],
    ));
    out
}

fn main() {
    for line in all_records() {
        println!("{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_round_trip_exactly() {
        let values = [0.1, 1.0 / 3.0, -2.5e-300, 6.02214076e23, sigmoid(0.7)];
        assert_eq!(parse_nums(&nums(&values)), values);
    }

    #[test]
    fn records_have_the_expected_shape() {
        let records = all_records();
        assert_eq!(records.len(), 14);
        assert!(records.iter().all(|r| r.split('|').count() >= 3));
        assert!(records[0].starts_with("sigmoid|-30|"));
    }

    #[test]
    fn closeness_rule_matches_python() {
        assert!(is_close(1.0, 1.0 + 1e-12, 1e-9, 0.0));
        assert!(!is_close(1.0, 1.0001, 1e-9, 0.0));
        assert!(
            is_close(0.0, 1e-13, 1e-9, 1e-12),
            "abs_tol handles values near zero"
        );
        assert!(!is_close(0.0, 1e-13, 1e-9, 0.0));
    }

    #[test]
    fn f32_needs_a_looser_tolerance() {
        let exact = sigmoid(0.7);
        let single = f64::from(1.0_f32 / (1.0 + (-0.7_f32).exp()));
        assert!(!is_close(single, exact, 1e-12, 0.0));
        assert!(is_close(single, exact, 1e-6, 0.0));
    }

    #[test]
    fn reference_values_are_right() {
        assert_eq!(
            matmul(&[1.0, 2.0, 3.0, 4.0], &[1.0, 0.0, 0.0, 1.0], 2, 2, 2),
            vec![1.0, 2.0, 3.0, 4.0]
        );
        assert_eq!(
            masked_mean(&[1.0, 3.0, 9.0, 9.0], 2, &[1, 0]),
            vec![1.0, 3.0]
        );
        assert!(is_close(
            softmax(&[1000.0, 999.0]).iter().sum(),
            1.0,
            1e-12,
            0.0
        ));
    }
}
