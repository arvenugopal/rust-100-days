//! AI 02: a Python module written in Rust.
//!
//! The plain functions hold the logic and are tested with `cargo test`.
//! The `#[pyfunction]` wrappers convert between Python and Rust types.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// Lowercase, keep letters, digits and apostrophes, split into words.
pub fn tokenize_words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// Dot product, or an error message when the lengths differ.
pub fn dot_product(a: &[f64], b: &[f64]) -> Result<f64, String> {
    if a.len() != b.len() {
        return Err(format!("length mismatch: {} vs {}", a.len(), b.len()));
    }
    Ok(a.iter().zip(b).map(|(x, y)| x * y).sum())
}

/// Python: textkit.tokenize("Great food!") -> ["great", "food"]
#[pyfunction]
fn tokenize(text: &str) -> Vec<String> {
    tokenize_words(text)
}

/// Python: textkit.dot([1.0, 2.0], [3.0, 4.0]) -> 11.0
/// A Rust error becomes a Python ValueError.
#[pyfunction]
fn dot(a: Vec<f64>, b: Vec<f64>) -> PyResult<f64> {
    dot_product(&a, &b).map_err(PyValueError::new_err)
}

/// Python: textkit.count_words(["a b", "b"]) -> {"a": 1, "b": 2}
#[pyfunction]
fn count_words(texts: Vec<String>) -> std::collections::BTreeMap<String, usize> {
    let mut counts = std::collections::BTreeMap::new();
    for text in &texts {
        for word in tokenize_words(text) {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
    counts
}

/// The module Python imports: `import textkit`.
#[pymodule]
fn textkit(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(tokenize, m)?)?;
    m.add_function(wrap_pyfunction!(dot, m)?)?;
    m.add_function(wrap_pyfunction!(count_words, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes() {
        assert_eq!(
            tokenize_words("Great food, isn't it?"),
            vec!["great", "food", "isn't", "it"]
        );
    }

    #[test]
    fn dot_checks_lengths() {
        assert_eq!(dot_product(&[1.0, 2.0], &[3.0, 4.0]), Ok(11.0));
        assert!(dot_product(&[1.0], &[]).is_err());
    }
}
