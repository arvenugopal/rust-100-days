// AI 01: Why Rust for AI: Numbers, Vectors and the Plan
// Most AI work is arithmetic on vectors of floats. These are the basic
// operations every later lesson builds on.

/// Exercise: multiply item by item and add up. None if the lengths differ.
pub fn dot(a: &[f32], b: &[f32]) -> Option<f32> {
    if a.len() != b.len() {
        return None;
    }
    Some(a.iter().zip(b).map(|(x, y)| x * y).sum())
}

/// The length (Euclidean norm) of a vector: sqrt(v · v).
pub fn length(v: &[f32]) -> f32 {
    dot(v, v).unwrap_or(0.0).sqrt()
}

/// Add two vectors item by item.
pub fn add(a: &[f32], b: &[f32]) -> Option<Vec<f32>> {
    if a.len() != b.len() {
        return None;
    }
    Some(a.iter().zip(b).map(|(x, y)| x + y).collect())
}

/// Multiply every item by `k`.
pub fn scale(v: &[f32], k: f32) -> Vec<f32> {
    v.iter().map(|x| x * k).collect()
}

/// Cosine similarity: 1 for the same direction, 0 for unrelated, -1 for opposite.
pub fn cosine(a: &[f32], b: &[f32]) -> Option<f32> {
    let (la, lb) = (length(a), length(b));
    if la == 0.0 || lb == 0.0 {
        return None;
    }
    Some(dot(a, b)? / (la * lb))
}

/// Add `count` copies of `x` in f32, the way a naive loop would.
pub fn sum_f32(x: f32, count: usize) -> f32 {
    let mut total = 0.0_f32;
    for _ in 0..count {
        total += x;
    }
    total
}

/// The same sum, accumulated in f64.
pub fn sum_f64(x: f32, count: usize) -> f64 {
    let mut total = 0.0_f64;
    for _ in 0..count {
        total += f64::from(x);
    }
    total
}

fn main() {
    let a = [1.0, 2.0, 3.0];
    let b = [4.0, 5.0, 6.0];
    println!("a · b = {:?}", dot(&a, &b));
    println!("length of [3, 4] = {}", length(&[3.0, 4.0]));
    println!("a + b = {:?}", add(&a, &b));
    println!("2 × a = {:?}", scale(&a, 2.0));
    println!("cosine(a, a) = {:?}", cosine(&a, &a));
    println!(
        "cosine([1,0], [0,1]) = {:?}",
        cosine(&[1.0, 0.0], &[0.0, 1.0])
    );

    let n = 10_000_000;
    println!("0.1 added {n} times in f32 = {}", sum_f32(0.1, n));
    println!("0.1 added {n} times in f64 = {:.3}", sum_f64(0.1, n));
    println!(
        "a model with 1 million weights needs {} MB in f32 and {} MB in f64",
        1_000_000 * std::mem::size_of::<f32>() / 1_000_000,
        1_000_000 * std::mem::size_of::<f64>() / 1_000_000
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_products() {
        assert_eq!(dot(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]), Some(32.0));
        assert_eq!(dot(&[1.0], &[1.0, 2.0]), None);
        assert_eq!(dot(&[], &[]), Some(0.0));
    }

    #[test]
    fn lengths_and_arithmetic() {
        assert_eq!(length(&[3.0, 4.0]), 5.0);
        assert_eq!(add(&[1.0, 2.0], &[3.0, 4.0]), Some(vec![4.0, 6.0]));
        assert_eq!(add(&[1.0], &[]), None);
        assert_eq!(scale(&[1.0, -2.0], 3.0), vec![3.0, -6.0]);
    }

    #[test]
    fn cosine_similarity() {
        let same = cosine(&[1.0, 2.0], &[2.0, 4.0]).unwrap();
        assert!((same - 1.0).abs() < 1e-6);
        assert!(cosine(&[1.0, 0.0], &[0.0, 1.0]).unwrap().abs() < 1e-6);
        assert!((cosine(&[1.0, 0.0], &[-1.0, 0.0]).unwrap() + 1.0).abs() < 1e-6);
        assert_eq!(cosine(&[0.0, 0.0], &[1.0, 1.0]), None);
    }

    #[test]
    fn f64_accumulates_more_accurately() {
        let exact = 100_000.0;
        let err32 = (f64::from(sum_f32(0.1, 1_000_000)) - exact).abs();
        let err64 = (sum_f64(0.1, 1_000_000) - exact).abs();
        assert!(err64 < err32);
    }
}
