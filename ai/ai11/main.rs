// AI 11: Embeddings and Masked Pooling
// Each word id looks up a learned vector; a sentence is the average of its real
// tokens' vectors (padding masked out); sigmoid(w · pooled + b) classifies it.

use std::collections::HashMap;

pub const PAD: usize = 0;
pub const UNK: usize = 1;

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

pub const TEST: [(&str, u8); 6] = [
    ("Friendly staff and tasty food", 1),
    ("Quick delivery and a warm welcome", 1),
    ("Clean room, lovely view", 1),
    ("Dirty room and rude staff", 0),
    ("Cold food and slow service", 0),
    ("Broken car and a long wait", 0),
];

// ---- from lessons 03, 09 and 10 ----

pub fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

pub struct Vocab {
    ids: HashMap<String, usize>,
}

impl Vocab {
    pub fn build(texts: &[&str]) -> Vocab {
        let mut all: Vec<String> = texts.iter().flat_map(|t| words(t)).collect();
        all.sort();
        all.dedup();
        let ids = all
            .into_iter()
            .enumerate()
            .map(|(i, w)| (w, i + 2))
            .collect();
        Vocab { ids }
    }

    pub fn len(&self) -> usize {
        self.ids.len() + 2
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    pub fn encode(&self, text: &str) -> Vec<usize> {
        words(text)
            .iter()
            .map(|w| self.ids.get(w).copied().unwrap_or(UNK))
            .collect()
    }
}

pub fn pad_or_truncate(ids: &[usize], len: usize) -> (Vec<usize>, Vec<u8>) {
    let keep = ids.len().min(len);
    let mut row = ids[..keep].to_vec();
    let mut mask = vec![1; keep];
    row.resize(len, PAD);
    mask.resize(len, 0);
    (row, mask)
}

pub struct Rng(u64);

impl Rng {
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

// ---- pooling ----

/// Exercise: average only the positions where mask is 1.
pub fn masked_mean(vectors: &[Vec<f64>], mask: &[u8]) -> Vec<f64> {
    let dim = vectors.first().map_or(0, Vec::len);
    let mut sum = vec![0.0; dim];
    let mut count = 0.0;
    for (v, &m) in vectors.iter().zip(mask) {
        if m == 1 {
            for (s, x) in sum.iter_mut().zip(v) {
                *s += x;
            }
            count += 1.0;
        }
    }
    if count > 0.0 {
        for s in &mut sum {
            *s /= count;
        }
    }
    sum
}

/// The mistake: averaging every position, padding included.
pub fn unmasked_mean(vectors: &[Vec<f64>]) -> Vec<f64> {
    masked_mean(vectors, &vec![1; vectors.len()])
}

// ---- the model ----

pub struct TextModel {
    pub embeddings: Vec<Vec<f64>>, // one row per word id
    pub w: Vec<f64>,
    pub b: f64,
}

impl TextModel {
    pub fn new(vocab_size: usize, dim: usize, rng: &mut Rng) -> TextModel {
        let embeddings = (0..vocab_size)
            .map(|id| {
                if id == PAD || id == UNK {
                    vec![0.0; dim]
                } else {
                    (0..dim).map(|_| rng.next_f64() * 0.1).collect()
                }
            })
            .collect();
        let w = (0..dim).map(|_| rng.next_f64() * 0.1).collect();
        TextModel {
            embeddings,
            w,
            b: 0.0,
        }
    }

    pub fn pooled(&self, ids: &[usize], mask: &[u8]) -> Vec<f64> {
        let vectors: Vec<Vec<f64>> = ids.iter().map(|&id| self.embeddings[id].clone()).collect();
        masked_mean(&vectors, mask)
    }

    /// Chance the sentence is positive.
    pub fn forward(&self, ids: &[usize], mask: &[u8]) -> f64 {
        let pooled = self.pooled(ids, mask);
        sigmoid(pooled.iter().zip(&self.w).map(|(p, w)| p * w).sum::<f64>() + self.b)
    }

    /// One gradient step on a batch of (ids, mask, label). Returns the batch loss.
    pub fn train_batch(&mut self, batch: &[(Vec<usize>, Vec<u8>, u8)], learning_rate: f64) -> f64 {
        let dim = self.w.len();
        let n = batch.len() as f64;
        let mut dw = vec![0.0; dim];
        let mut db = 0.0;
        let mut d_emb: HashMap<usize, Vec<f64>> = HashMap::new();
        let mut loss = 0.0;

        for (ids, mask, label) in batch {
            let pooled = self.pooled(ids, mask);
            let p = sigmoid(pooled.iter().zip(&self.w).map(|(a, b)| a * b).sum::<f64>() + self.b);
            let y = f64::from(*label);
            loss -= y * p.max(1e-12).ln() + (1.0 - y) * (1.0 - p).max(1e-12).ln();

            let d_out = p - y;
            for k in 0..dim {
                dw[k] += d_out * pooled[k];
            }
            db += d_out;
            let real = mask.iter().filter(|&&m| m == 1).count() as f64;
            for (&id, &m) in ids.iter().zip(mask) {
                if m == 1 && id != UNK {
                    let row = d_emb.entry(id).or_insert_with(|| vec![0.0; dim]);
                    for k in 0..dim {
                        row[k] += d_out * self.w[k] / real;
                    }
                }
            }
        }

        for k in 0..dim {
            self.w[k] -= learning_rate * dw[k] / n;
        }
        self.b -= learning_rate * db / n;
        for (id, grad) in d_emb {
            for k in 0..dim {
                self.embeddings[id][k] -= learning_rate * grad[k] / n;
            }
        }
        loss / n
    }

    /// How positive this word's embedding points: w · e.
    pub fn word_score(&self, vocab: &Vocab, word: &str) -> f64 {
        let id = vocab.encode(word).first().copied().unwrap_or(UNK);
        self.embeddings[id]
            .iter()
            .zip(&self.w)
            .map(|(e, w)| e * w)
            .sum()
    }
}

pub fn prepare(
    vocab: &Vocab,
    data: &[(&str, u8)],
    max_len: usize,
) -> Vec<(Vec<usize>, Vec<u8>, u8)> {
    data.iter()
        .map(|(text, label)| {
            let (ids, mask) = pad_or_truncate(&vocab.encode(text), max_len);
            (ids, mask, *label)
        })
        .collect()
}

pub fn train(epochs: usize) -> (Vocab, TextModel, Vec<f64>) {
    let texts: Vec<&str> = TRAIN.iter().map(|(t, _)| *t).collect();
    let vocab = Vocab::build(&texts);
    let mut model = TextModel::new(vocab.len(), 8, &mut Rng(7));
    let data = prepare(&vocab, &TRAIN, 8);
    let mut losses = Vec::new();
    for _ in 0..epochs {
        let mut total = 0.0;
        for batch in data.chunks(4) {
            total += model.train_batch(batch, 2.0);
        }
        losses.push(total / data.chunks(4).len() as f64);
    }
    (vocab, model, losses)
}

pub fn accuracy(vocab: &Vocab, model: &TextModel, data: &[(&str, u8)]) -> f64 {
    let prepared = prepare(vocab, data, 8);
    let right = prepared
        .iter()
        .filter(|(ids, mask, label)| u8::from(model.forward(ids, mask) > 0.5) == *label)
        .count();
    right as f64 / data.len() as f64
}

fn main() {
    let sentence = vec![vec![2.0, 4.0], vec![4.0, 8.0]];
    let mut padded = sentence.clone();
    padded.extend([vec![0.0, 0.0], vec![0.0, 0.0]]);
    println!("masked mean:   {:?}", masked_mean(&padded, &[1, 1, 0, 0]));
    println!(
        "unmasked mean: {:?} (padding watered it down)",
        unmasked_mean(&padded)
    );

    let (vocab, model, losses) = train(300);
    for epoch in [1, 10, 50, 100, 300] {
        println!("epoch {epoch:>3}: loss {:.4}", losses[epoch - 1]);
    }
    println!(
        "train accuracy {:.0}%",
        100.0 * accuracy(&vocab, &model, &TRAIN)
    );
    println!(
        "test accuracy  {:.0}%",
        100.0 * accuracy(&vocab, &model, &TEST)
    );

    for word in [
        "friendly", "clean", "tasty", "and", "rude", "bland", "dirty",
    ] {
        println!(
            "  {word:<9} learned score {:+.2}",
            model.word_score(&vocab, word)
        );
    }
    for text in [
        "Friendly staff and tasty food",
        "Rude staff and a long wait",
        "Amazing pizza",
    ] {
        let (ids, mask) = pad_or_truncate(&vocab.encode(text), 8);
        println!(
            "{text:?} -> {:.0}% positive",
            100.0 * model.forward(&ids, &mask)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masking_ignores_padding() {
        let a = vec![vec![2.0, 4.0], vec![4.0, 8.0]];
        let mut b = a.clone();
        b.push(vec![0.0, 0.0]);
        b.push(vec![9.0, 9.0]); // even non-zero filler is ignored
        assert_eq!(masked_mean(&a, &[1, 1]), vec![3.0, 6.0]);
        assert_eq!(masked_mean(&b, &[1, 1, 0, 0]), vec![3.0, 6.0]);
        assert_ne!(unmasked_mean(&b), vec![3.0, 6.0]);
    }

    #[test]
    fn all_padding_gives_zeros_not_nan() {
        assert_eq!(masked_mean(&[vec![1.0, 1.0]], &[0]), vec![0.0, 0.0]);
    }

    #[test]
    fn padding_length_does_not_change_the_prediction() {
        let (vocab, model, _) = train(50);
        let ids = vocab.encode("friendly staff");
        let (a, ma) = pad_or_truncate(&ids, 4);
        let (b, mb) = pad_or_truncate(&ids, 8);
        assert!((model.forward(&a, &ma) - model.forward(&b, &mb)).abs() < 1e-12);
    }

    #[test]
    fn loss_falls_and_model_generalises() {
        let (vocab, model, losses) = train(300);
        assert!(losses.last().unwrap() < &(losses[0] * 0.2));
        assert_eq!(accuracy(&vocab, &model, &TRAIN), 1.0);
        assert!(accuracy(&vocab, &model, &TEST) >= 5.0 / 6.0);
    }

    #[test]
    fn embeddings_learn_sentiment() {
        let (vocab, model, _) = train(300);
        assert!(model.word_score(&vocab, "friendly") > 0.0);
        assert!(model.word_score(&vocab, "rude") < 0.0);
        assert_eq!(
            model.word_score(&vocab, "pizza"),
            0.0,
            "unknown words stay at zero"
        );
    }
}
