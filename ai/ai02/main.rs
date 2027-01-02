// AI 02: Rust and Python Together
// The plain Rust logic behind the `textkit` Python module in pybridge/.
// Write and test this first; the PyO3 wrappers only convert types around it.

use std::collections::BTreeMap;

/// Lowercase, keep letters, digits and apostrophes, split into words.
pub fn tokenize_words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// Dot product, or an error message when the lengths differ.
/// In Python this error becomes a ValueError.
pub fn dot_product(a: &[f64], b: &[f64]) -> Result<f64, String> {
    if a.len() != b.len() {
        return Err(format!("length mismatch: {} vs {}", a.len(), b.len()));
    }
    Ok(a.iter().zip(b).map(|(x, y)| x * y).sum())
}

/// Exercise: how often each word appears across all texts, sorted by word.
pub fn count_words(texts: &[&str]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for text in texts {
        for word in tokenize_words(text) {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
    counts
}

/// What Python would see: the Rust value written in Python syntax.
pub fn as_python_list(words: &[String]) -> String {
    // Python quotes with ' unless the word itself contains one.
    let items: Vec<String> = words
        .iter()
        .map(|w| {
            if w.contains('\'') {
                format!("\"{w}\"")
            } else {
                format!("'{w}'")
            }
        })
        .collect();
    format!("[{}]", items.join(", "))
}

fn main() {
    let words = tokenize_words("Great food, isn't it?");
    println!("tokenize_words -> {}", as_python_list(&words));
    println!(
        "dot_product -> {:?}",
        dot_product(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0])
    );
    println!("dot_product (bad) -> {:?}", dot_product(&[1.0], &[]));
    println!(
        "count_words -> {:?}",
        count_words(&["good food", "good view", "Good!"])
    );
    println!("build the Python module: see pybridge/ and this lesson's README");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_like_the_python_module() {
        assert_eq!(
            tokenize_words("Great food, isn't it?"),
            vec!["great", "food", "isn't", "it"]
        );
        assert!(tokenize_words("...!").is_empty());
    }

    #[test]
    fn dot_checks_lengths() {
        assert_eq!(dot_product(&[1.0, 2.0], &[3.0, 4.0]), Ok(11.0));
        assert_eq!(
            dot_product(&[1.0], &[]),
            Err("length mismatch: 1 vs 0".to_string())
        );
    }

    #[test]
    fn counts_across_texts() {
        let counts = count_words(&["good food", "good view"]);
        let pairs: Vec<(&str, usize)> = counts.iter().map(|(w, c)| (w.as_str(), *c)).collect();
        assert_eq!(pairs, vec![("food", 1), ("good", 2), ("view", 1)]);
    }

    #[test]
    fn python_style_output() {
        assert_eq!(as_python_list(&["a".into(), "b".into()]), "['a', 'b']");
        assert_eq!(as_python_list(&["isn't".into()]), "[\"isn't\"]");
    }
}
