// AI 03: Text to Tokens
// Models need numbers. Normalise the text, split it into words, give each
// known word an id, and map everything else to <unk>.

use std::collections::HashMap;

pub const PAD: usize = 0;
pub const UNK: usize = 1;

/// Training sentences: (text, 1 = positive, 0 = negative).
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

/// Lowercase and split on anything that isn't a letter, digit or apostrophe.
pub fn normalise_and_split(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

pub struct Vocab {
    words: Vec<String>,          // id -> word
    ids: HashMap<String, usize>, // word -> id
}

impl Vocab {
    /// Build from training text: count, drop rare words, sort, assign ids.
    pub fn build(texts: &[&str], min_count: usize) -> Vocab {
        let mut counts: HashMap<String, usize> = HashMap::new();
        for text in texts {
            for word in normalise_and_split(text) {
                *counts.entry(word).or_insert(0) += 1;
            }
        }
        let mut kept: Vec<(String, usize)> = counts
            .into_iter()
            .filter(|(_, count)| *count >= min_count)
            .collect();
        // Most common first; ties alphabetical, so ids never depend on input order.
        kept.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        let mut words = vec!["<pad>".to_string(), "<unk>".to_string()];
        words.extend(kept.into_iter().map(|(w, _)| w));
        let ids = words
            .iter()
            .enumerate()
            .map(|(i, w)| (w.clone(), i))
            .collect();
        Vocab { words, ids }
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.len() <= 2
    }

    pub fn id(&self, word: &str) -> usize {
        self.ids.get(word).copied().unwrap_or(UNK)
    }

    /// The word for an id ("<unk>" for an id that doesn't exist).
    pub fn word(&self, id: usize) -> &str {
        self.words.get(id).map_or("<unk>", String::as_str)
    }

    /// Exercise: text to ids, unknown words become UNK.
    pub fn encode(&self, text: &str) -> Vec<usize> {
        normalise_and_split(text)
            .iter()
            .map(|w| self.id(w))
            .collect()
    }

    /// Ids back to words, joined with spaces. Padding is skipped.
    pub fn decode(&self, ids: &[usize]) -> String {
        ids.iter()
            .filter(|&&id| id != PAD)
            .map(|&id| self.word(id))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Fraction of words in `texts` that the vocabulary doesn't know.
pub fn unknown_rate(vocab: &Vocab, texts: &[&str]) -> f64 {
    let ids: Vec<usize> = texts.iter().flat_map(|t| vocab.encode(t)).collect();
    if ids.is_empty() {
        return 0.0;
    }
    ids.iter().filter(|&&id| id == UNK).count() as f64 / ids.len() as f64
}

fn main() {
    let texts: Vec<&str> = TRAIN.iter().map(|(t, _)| *t).collect();
    let vocab = Vocab::build(&texts, 1);
    println!(
        "vocabulary size: {} (including <pad> and <unk>)",
        vocab.len()
    );
    println!(
        "first ids: {:?}",
        (0..8).map(|i| vocab.word(i)).collect::<Vec<_>>()
    );

    let sentence = "Friendly staff but the soup was cold!";
    let ids = vocab.encode(sentence);
    println!(
        "{sentence:?}\n  tokens {:?}\n  ids    {ids:?}\n  back   {:?}",
        normalise_and_split(sentence),
        vocab.decode(&ids)
    );

    let small = Vocab::build(&texts, 2);
    println!(
        "with min_count 2: size {}, encode -> {:?}",
        small.len(),
        small.decode(&small.encode(sentence))
    );
    let new_text = ["Amazing pizza and a friendly chef"];
    println!(
        "unknown rate on new text: {:.0}%",
        100.0 * unknown_rate(&vocab, &new_text)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vocab() -> Vocab {
        let texts: Vec<&str> = TRAIN.iter().map(|(t, _)| *t).collect();
        Vocab::build(&texts, 1)
    }

    #[test]
    fn splits_and_lowercases() {
        assert_eq!(
            normalise_and_split("Great food, isn't it?!"),
            vec!["great", "food", "isn't", "it"]
        );
        assert!(normalise_and_split("  ... ").is_empty());
    }

    #[test]
    fn special_tokens_come_first() {
        let v = vocab();
        assert_eq!(v.decode(&[UNK]), "<unk>");
        assert_eq!(v.id("<pad>"), PAD);
        assert_eq!(
            v.id("and"),
            2,
            "the most common word gets the first free id"
        );
    }

    #[test]
    fn ids_do_not_depend_on_order() {
        let a = Vocab::build(&["b a", "a c"], 1);
        let b = Vocab::build(&["a c", "b a"], 1);
        assert_eq!(a.encode("a b c"), b.encode("a b c"));
        assert_eq!(a.encode("a b c"), vec![2, 3, 4]);
    }

    #[test]
    fn encode_decode_round_trip_and_unknowns() {
        let v = vocab();
        let ids = v.encode("Friendly staff, amazing pizza");
        assert_eq!(ids[2], UNK);
        assert_eq!(ids[3], UNK);
        assert_eq!(v.decode(&ids), "friendly staff <unk> <unk>");
        assert_eq!(v.decode(&[v.id("great"), PAD, PAD]), "great");
    }

    #[test]
    fn min_count_shrinks_the_vocab() {
        let texts: Vec<&str> = TRAIN.iter().map(|(t, _)| *t).collect();
        assert!(Vocab::build(&texts, 2).len() < vocab().len());
        assert!(!vocab().is_empty());
    }

    #[test]
    fn unknown_rate_measures_coverage() {
        let v = vocab();
        assert_eq!(unknown_rate(&v, &["great food"]), 0.0);
        assert_eq!(unknown_rate(&v, &["great pizza"]), 0.5);
    }
}
