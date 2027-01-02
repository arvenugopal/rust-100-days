// AI 14: Putting It Together, Saving the Model, and Next Steps
// The whole pipeline in one file: text -> tokens -> ids -> padded batch ->
// embeddings -> masked mean -> sigmoid. Train it, save it, load it, use it.

use std::collections::HashMap;
use std::fmt::Write as _;

pub const PAD: usize = 0;
pub const UNK: usize = 1;
pub const MAX_LEN: usize = 8;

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

// ---------- 1. text to ids (lesson 03) ----------

pub fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Vocab {
    pub words: Vec<String>, // id -> word, ids 0 and 1 reserved
}

impl Vocab {
    pub fn build(texts: &[&str]) -> Vocab {
        let mut all: Vec<String> = texts.iter().flat_map(|t| words(t)).collect();
        all.sort();
        all.dedup();
        let mut list = vec!["<pad>".to_string(), "<unk>".to_string()];
        list.extend(all);
        Vocab { words: list }
    }

    pub fn encode(&self, text: &str) -> Vec<usize> {
        let index: HashMap<&str, usize> = self
            .words
            .iter()
            .enumerate()
            .map(|(i, w)| (w.as_str(), i))
            .collect();
        words(text)
            .iter()
            .map(|w| index.get(w.as_str()).copied().unwrap_or(UNK))
            .collect()
    }
}

// ---------- 2. padding and masks (lesson 10) ----------

pub fn pad_or_truncate(ids: &[usize], len: usize) -> (Vec<usize>, Vec<u8>) {
    let keep = ids.len().min(len);
    let mut row = ids[..keep].to_vec();
    let mut mask = vec![1; keep];
    row.resize(len, PAD);
    mask.resize(len, 0);
    (row, mask)
}

// ---------- 3. the model (lessons 06, 09, 11) ----------

pub struct Rng(pub u64);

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

#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub embeddings: Vec<Vec<f64>>,
    pub w: Vec<f64>,
    pub b: f64,
}

impl Model {
    pub fn new(vocab_size: usize, dim: usize, rng: &mut Rng) -> Model {
        let embeddings = (0..vocab_size)
            .map(|id| {
                if id < 2 {
                    vec![0.0; dim]
                } else {
                    (0..dim).map(|_| rng.next_f64() * 0.1).collect()
                }
            })
            .collect();
        Model {
            embeddings,
            w: (0..dim).map(|_| rng.next_f64() * 0.1).collect(),
            b: 0.0,
        }
    }

    fn pooled(&self, ids: &[usize], mask: &[u8]) -> Vec<f64> {
        let mut sum = vec![0.0; self.w.len()];
        let real = mask.iter().filter(|&&m| m == 1).count();
        for (&id, &m) in ids.iter().zip(mask) {
            if m == 1 {
                for (s, e) in sum.iter_mut().zip(&self.embeddings[id]) {
                    *s += e;
                }
            }
        }
        if real > 0 {
            sum.iter_mut().for_each(|s| *s /= real as f64);
        }
        sum
    }

    pub fn forward(&self, ids: &[usize], mask: &[u8]) -> f64 {
        let pooled = self.pooled(ids, mask);
        sigmoid(pooled.iter().zip(&self.w).map(|(p, w)| p * w).sum::<f64>() + self.b)
    }

    pub fn train_batch(&mut self, batch: &[(Vec<usize>, Vec<u8>, u8)], lr: f64) {
        let dim = self.w.len();
        let n = batch.len() as f64;
        let (mut dw, mut db) = (vec![0.0; dim], 0.0);
        let mut d_emb: HashMap<usize, Vec<f64>> = HashMap::new();
        for (ids, mask, label) in batch {
            let pooled = self.pooled(ids, mask);
            let p = sigmoid(pooled.iter().zip(&self.w).map(|(a, b)| a * b).sum::<f64>() + self.b);
            let d_out = p - f64::from(*label);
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
            self.w[k] -= lr * dw[k] / n;
        }
        self.b -= lr * db / n;
        for (id, g) in d_emb {
            for k in 0..dim {
                self.embeddings[id][k] -= lr * g[k] / n;
            }
        }
    }
}

// ---------- 4. the classifier: vocab + model ----------

#[derive(Debug, Clone, PartialEq)]
pub struct Classifier {
    pub vocab: Vocab,
    pub model: Model,
}

impl Classifier {
    pub fn train(data: &[(&str, u8)], dim: usize, epochs: usize, seed: u64) -> Classifier {
        let texts: Vec<&str> = data.iter().map(|(t, _)| *t).collect();
        let vocab = Vocab::build(&texts);
        let mut model = Model::new(vocab.words.len(), dim, &mut Rng(seed));
        let prepared: Vec<(Vec<usize>, Vec<u8>, u8)> = data
            .iter()
            .map(|(t, y)| {
                let (ids, mask) = pad_or_truncate(&vocab.encode(t), MAX_LEN);
                (ids, mask, *y)
            })
            .collect();
        for _ in 0..epochs {
            for batch in prepared.chunks(4) {
                model.train_batch(batch, 2.0);
            }
        }
        Classifier { vocab, model }
    }

    /// Chance that `text` is positive.
    pub fn predict(&self, text: &str) -> f64 {
        let (ids, mask) = pad_or_truncate(&self.vocab.encode(text), MAX_LEN);
        self.model.forward(&ids, &mask)
    }

    pub fn accuracy(&self, data: &[(&str, u8)]) -> f64 {
        let right = data
            .iter()
            .filter(|(t, y)| u8::from(self.predict(t) > 0.5) == *y)
            .count();
        right as f64 / data.len() as f64
    }

    /// Exercise: save everything needed to rebuild the classifier, as plain text.
    pub fn save(&self) -> String {
        let mut out = String::from("textclassifier v1\n");
        let _ = writeln!(out, "dim {}", self.model.w.len());
        let _ = writeln!(out, "bias {}", self.model.b);
        let _ = writeln!(out, "weights {}", join(&self.model.w));
        for (word, row) in self.vocab.words.iter().zip(&self.model.embeddings) {
            let _ = writeln!(out, "word {word} {}", join(row));
        }
        out
    }

    pub fn load(text: &str) -> Result<Classifier, String> {
        let mut lines = text.lines();
        if lines.next() != Some("textclassifier v1") {
            return Err("not a textclassifier v1 file".into());
        }
        let mut dim = None;
        let (mut b, mut w) = (None, None);
        let (mut words_list, mut embeddings) = (Vec::new(), Vec::new());
        for (n, line) in lines.enumerate() {
            let line_no = n + 2;
            let mut parts = line.split_whitespace();
            match parts.next() {
                Some("dim") => dim = parts.next().and_then(|d| d.parse::<usize>().ok()),
                Some("bias") => b = parts.next().and_then(|x| x.parse::<f64>().ok()),
                Some("weights") => w = Some(parse_floats(parts, line_no)?),
                Some("word") => {
                    let word = parts
                        .next()
                        .ok_or(format!("line {line_no}: word missing"))?;
                    words_list.push(word.to_string());
                    embeddings.push(parse_floats(parts, line_no)?);
                }
                Some(other) => return Err(format!("line {line_no}: unknown field {other}")),
                None => {}
            }
        }
        let dim = dim.ok_or("dim missing")?;
        let w = w.ok_or("weights missing")?;
        if w.len() != dim || embeddings.iter().any(|e| e.len() != dim) {
            return Err(format!("every vector must have {dim} numbers"));
        }
        Ok(Classifier {
            vocab: Vocab { words: words_list },
            model: Model {
                embeddings,
                w,
                b: b.ok_or("bias missing")?,
            },
        })
    }
}

fn join(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_floats<'a>(
    parts: impl Iterator<Item = &'a str>,
    line_no: usize,
) -> Result<Vec<f64>, String> {
    parts
        .map(|p| {
            p.parse::<f64>()
                .map_err(|_| format!("line {line_no}: {p:?} is not a number"))
        })
        .collect()
}

fn main() -> Result<(), String> {
    let classifier = Classifier::train(&TRAIN, 8, 300, 7);
    println!(
        "vocabulary: {} words, embedding size 8",
        classifier.vocab.words.len()
    );
    println!("train accuracy {:.0}%", 100.0 * classifier.accuracy(&TRAIN));
    println!("test accuracy  {:.0}%", 100.0 * classifier.accuracy(&TEST));

    let path = std::env::temp_dir().join("rust_for_ai_classifier.txt");
    std::fs::write(&path, classifier.save()).map_err(|e| e.to_string())?;
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let loaded = Classifier::load(&text)?;
    println!(
        "saved {} bytes to {} and loaded it back: same model? {}",
        text.len(),
        path.display(),
        loaded == classifier
    );

    for sentence in [
        "The staff were friendly and the food was great",
        "Cold room and a rude driver",
        "The view",
    ] {
        println!(
            "{:>5.1}% positive  {sentence:?}",
            100.0 * loaded.predict(sentence)
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pipeline_learns() {
        let c = Classifier::train(&TRAIN, 8, 300, 7);
        assert_eq!(c.accuracy(&TRAIN), 1.0);
        assert!(c.accuracy(&TEST) >= 5.0 / 6.0);
    }

    #[test]
    fn save_and_load_give_the_same_model() {
        let c = Classifier::train(&TRAIN, 4, 100, 3);
        let loaded = Classifier::load(&c.save()).unwrap();
        assert_eq!(loaded, c);
        for (text, _) in TEST {
            assert_eq!(loaded.predict(text), c.predict(text));
        }
    }

    #[test]
    fn load_rejects_bad_files() {
        assert!(Classifier::load("hello").is_err());
        assert!(Classifier::load("textclassifier v1\ndim 2\nbias 0\nweights 1\n").is_err());
        assert!(
            Classifier::load("textclassifier v1\ndim 1\nbias 0\nweights x\n")
                .unwrap_err()
                .contains("not a number")
        );
    }

    #[test]
    fn same_seed_same_model() {
        assert_eq!(
            Classifier::train(&TRAIN, 4, 20, 9),
            Classifier::train(&TRAIN, 4, 20, 9)
        );
    }
}
