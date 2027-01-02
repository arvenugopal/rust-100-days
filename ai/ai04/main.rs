// AI 04: Learning Word Weights
// Count each word on the positive and negative side, turn the counts into a
// log-ratio weight, and add weights up to score a sentence (naive Bayes).

use std::collections::{HashMap, HashSet};

pub const TRAIN: [(&str, u8); 12] = [
    ("Great food and friendly staff!", 1),
    ("The room was clean and quiet.", 1),
    ("Lovely view and a warm welcome.", 1),
    ("Fast delivery, great price.", 1),
    ("Friendly driver and a clean car.", 1),
    ("Tasty food, quick service.", 1),
    ("The soup was cold and bland.", 0),
    ("Slow service and rude staff.", 0),
    ("The room was dirty and noisy.", 0),
    ("Late delivery and a broken box.", 0),
    ("Bland food and a long wait.", 0),
    ("Rude driver, dirty car.", 0),
];

/// Sentences the model never sees while training.
pub const TEST: [(&str, u8); 6] = [
    ("Friendly staff and tasty food", 1),
    ("Quick delivery and a warm welcome", 1),
    ("Clean room, lovely view", 1),
    ("Dirty room and rude staff", 0),
    ("Cold food and slow service", 0),
    ("Broken car and a long wait", 0),
];

pub fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// Words with their weights, strongest first.
pub type Ranked = Vec<(String, f64)>;

pub struct WordWeights {
    pub bias: f64,
    pub weights: HashMap<String, f64>,
}

impl WordWeights {
    pub fn train(examples: &[(&str, u8)]) -> WordWeights {
        let mut pos: HashMap<String, f64> = HashMap::new();
        let mut neg: HashMap<String, f64> = HashMap::new();
        let mut vocab: HashSet<String> = HashSet::new();
        let (mut pos_docs, mut neg_docs) = (0.0_f64, 0.0_f64);

        for (text, label) in examples {
            let counts = if *label == 1 { &mut pos } else { &mut neg };
            for w in words(text) {
                *counts.entry(w.clone()).or_insert(0.0) += 1.0;
                vocab.insert(w);
            }
            if *label == 1 {
                pos_docs += 1.0;
            } else {
                neg_docs += 1.0;
            }
        }

        let v = vocab.len() as f64;
        let pos_total: f64 = pos.values().sum();
        let neg_total: f64 = neg.values().sum();
        let weights = vocab
            .into_iter()
            .map(|w| {
                let p = (pos.get(&w).unwrap_or(&0.0) + 1.0) / (pos_total + v);
                let n = (neg.get(&w).unwrap_or(&0.0) + 1.0) / (neg_total + v);
                (w, p.ln() - n.ln())
            })
            .collect();
        // With no examples on one side, fall back to a neutral bias.
        let bias = if pos_docs > 0.0 && neg_docs > 0.0 {
            (pos_docs / neg_docs).ln()
        } else {
            0.0
        };
        WordWeights { bias, weights }
    }

    pub fn weight(&self, word: &str) -> f64 {
        self.weights.get(word).copied().unwrap_or(0.0)
    }

    pub fn score(&self, text: &str) -> f64 {
        self.bias + words(text).iter().map(|w| self.weight(w)).sum::<f64>()
    }

    /// Exercise: 1 for positive, 0 for negative.
    pub fn predict(&self, text: &str) -> u8 {
        u8::from(self.score(text) > 0.0)
    }

    /// Each word with its contribution, in sentence order.
    pub fn explain(&self, text: &str) -> Vec<(String, f64)> {
        words(text)
            .into_iter()
            .map(|w| {
                let x = self.weight(&w);
                (w, x)
            })
            .collect()
    }

    /// The `n` most positive and most negative words.
    pub fn strongest(&self, n: usize) -> (Ranked, Ranked) {
        let mut all: Ranked = self.weights.iter().map(|(w, x)| (w.clone(), *x)).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let top = all.iter().take(n).cloned().collect();
        let bottom = all.iter().rev().take(n).cloned().collect();
        (top, bottom)
    }
}

pub fn accuracy(model: &WordWeights, examples: &[(&str, u8)]) -> f64 {
    let right = examples
        .iter()
        .filter(|(t, label)| model.predict(t) == *label)
        .count();
    right as f64 / examples.len() as f64
}

fn main() {
    let model = WordWeights::train(&TRAIN);
    let (top, bottom) = model.strongest(4);
    println!("bias {:.2}", model.bias);
    println!("most positive: {top:.2?}");
    println!("most negative: {bottom:.2?}");
    println!(
        "weight of 'and': {:.2} (appears on both sides)",
        model.weight("and")
    );

    println!("train accuracy {:.0}%", 100.0 * accuracy(&model, &TRAIN));
    println!("test accuracy  {:.0}%", 100.0 * accuracy(&model, &TEST));

    for text in ["Friendly staff and tasty food", "not friendly at all"] {
        println!(
            "{text:?}: score {:.2} -> {}",
            model.score(text),
            model.predict(text)
        );
        for (w, x) in model.explain(text) {
            println!("    {w:<10} {x:+.2}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clue_words_get_the_right_sign() {
        let m = WordWeights::train(&TRAIN);
        assert!(m.weight("friendly") > 0.5);
        assert!(m.weight("rude") < -0.5);
        assert!(
            m.weight("and").abs() < 0.3,
            "a word on both sides is a weak clue"
        );
        assert_eq!(m.weight("pizza"), 0.0, "unknown words add nothing");
    }

    #[test]
    fn balanced_data_means_zero_bias() {
        let m = WordWeights::train(&TRAIN);
        assert!(m.bias.abs() < 1e-12);
    }

    #[test]
    fn learns_the_training_set_and_generalises() {
        let m = WordWeights::train(&TRAIN);
        assert_eq!(accuracy(&m, &TRAIN), 1.0);
        assert_eq!(accuracy(&m, &TEST), 1.0);
    }

    #[test]
    fn explanation_adds_up_to_the_score() {
        let m = WordWeights::train(&TRAIN);
        let text = "Cold food and slow service";
        let total: f64 = m.explain(text).iter().map(|(_, x)| x).sum();
        assert!((m.bias + total - m.score(text)).abs() < 1e-9);
    }

    #[test]
    fn the_naive_model_ignores_word_order() {
        let m = WordWeights::train(&TRAIN);
        assert_eq!(
            m.predict("not friendly"),
            1,
            "'not' is unknown, so 'friendly' wins"
        );
    }
}
