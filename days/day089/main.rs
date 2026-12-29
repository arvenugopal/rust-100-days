// Day 089: Cosine / overlap scoring
// Cosine compares weighted term vectors regardless of length; Jaccard and Dice
// compare plain term sets. Empty input scores 0, never NaN.
use std::collections::{BTreeMap, BTreeSet};

/// A small shop help centre used as the document set in Days 86 to 92.
pub const DOCS: [(&str, &str); 5] = [
    (
        "returns",
        "Returns policy. You can return most items within 30 days of delivery for a full refund. \
         Items must be unused and in their original box. Gift cards and opened earphones cannot be returned. \
         Refunds go back to the card you paid with within 5 working days.",
    ),
    (
        "shipping",
        "Shipping. Orders over 500 rupees ship free. Smaller orders pay a 40 rupee delivery fee. \
         Most orders arrive in 3 to 5 days. Express delivery arrives the next day and costs 120 rupees.",
    ),
    (
        "hours",
        "Opening hours. The shop is open from 10 am to 8 pm, Monday to Saturday. \
         On Sundays we open from 11 am to 6 pm. We are closed on national holidays.",
    ),
    (
        "gift-cards",
        "Gift cards. Gift cards are sold in amounts from 500 to 10000 rupees and are valid for one year. \
         They can be used online and in the shop, but cannot be exchanged for cash.",
    ),
    (
        "membership",
        "Membership. Members pay 299 rupees a year and get free express delivery, early access to sales \
         and 5 percent off every order. You can cancel the membership at any time from your account page.",
    ),
];

// ---- text to terms, from Day 87 ----
/// Sorted, so binary_search works.
pub const STOPWORDS: [&str; 45] = [
    "a", "about", "after", "all", "am", "an", "and", "any", "are", "as", "at", "be", "by", "can",
    "do", "for", "from", "get", "how", "i", "if", "in", "is", "it", "me", "most", "my", "of", "on",
    "or", "our", "so", "that", "the", "their", "them", "they", "this", "to", "we", "what", "when",
    "will", "with", "you",
];

pub fn is_stopword(w: &str) -> bool {
    STOPWORDS.binary_search(&w).is_ok()
}

pub fn tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect()
}

/// A few suffix rules. The stem must keep at least 3 letters.
pub fn stem(word: &str) -> String {
    const KEEP: [&str; 3] = ["series", "species", "news"];
    if KEEP.contains(&word) || word.chars().any(|c| c.is_ascii_digit()) {
        return word.to_string();
    }
    // exercise: -ies -> -y
    if let Some(base) = word.strip_suffix("ies").filter(|b| b.len() >= 3) {
        return format!("{base}y");
    }
    // "es" only after s, x, z, ch or sh (boxes, watches); "rupees" just loses the "s"
    let es_base = word
        .strip_suffix("es")
        .filter(|b| b.ends_with(['s', 'x', 'z']) || b.ends_with("ch") || b.ends_with("sh"));
    if let Some(base) = es_base.filter(|b| b.len() >= 3) {
        return base.to_string();
    }
    for suffix in ["ing", "ed", "s"] {
        if let Some(base) = word
            .strip_suffix(suffix)
            .filter(|b| b.len() >= 3 && !b.ends_with('s'))
        {
            return base.to_string();
        }
    }
    word.to_string()
}

pub fn terms(text: &str) -> Vec<String> {
    tokens(text)
        .into_iter()
        .filter(|w| !is_stopword(w))
        .map(|w| stem(&w))
        .collect()
}
// ---- end of text helpers ----

pub type Vector = BTreeMap<String, f64>;

/// How often each term appears in one text.
pub fn term_counts(text: &str) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for t in terms(text) {
        *counts.entry(t).or_insert(0) += 1;
    }
    counts
}

/// Term frequency: count divided by the number of terms in the text.
pub fn tf(text: &str) -> Vector {
    let counts = term_counts(text);
    let total: usize = counts.values().sum();
    counts
        .into_iter()
        .map(|(t, c)| (t, c as f64 / total.max(1) as f64))
        .collect()
}

/// Inverse document frequency: ln((1 + N) / (1 + df)) + 1, so no term scores zero.
pub fn idf(docs: &[&str]) -> Vector {
    let mut df: BTreeMap<String, usize> = BTreeMap::new();
    for d in docs {
        for t in term_counts(d).into_keys() {
            *df.entry(t).or_insert(0) += 1;
        }
    }
    let n = docs.len() as f64;
    df.into_iter()
        .map(|(t, f)| (t, ((1.0 + n) / (1.0 + f as f64)).ln() + 1.0))
        .collect()
}

pub fn tfidf(text: &str, idf: &Vector) -> Vector {
    tf(text)
        .into_iter()
        .map(|(t, w)| {
            let i = idf.get(&t).copied().unwrap_or(1.0);
            (t, w * i)
        })
        .collect()
}

pub fn dot(a: &Vector, b: &Vector) -> f64 {
    let (small, big) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    small
        .iter()
        .filter_map(|(t, w)| big.get(t).map(|v| w * v))
        .sum()
}

pub fn norm(v: &Vector) -> f64 {
    v.values().map(|w| w * w).sum::<f64>().sqrt()
}

pub fn cosine(a: &Vector, b: &Vector) -> f64 {
    let d = norm(a) * norm(b);
    if d == 0.0 {
        0.0
    } else {
        dot(a, b) / d + 0.0 // + 0.0 turns -0.0 (an empty float sum) into 0.0
    }
}

fn term_set(text: &str) -> BTreeSet<String> {
    terms(text).into_iter().collect()
}

pub fn jaccard(a: &str, b: &str) -> f64 {
    let (x, y) = (term_set(a), term_set(b));
    let union = x.union(&y).count();
    if union == 0 {
        0.0
    } else {
        x.intersection(&y).count() as f64 / union as f64
    }
}

/// Exercise.
pub fn dice(a: &str, b: &str) -> f64 {
    let (x, y) = (term_set(a), term_set(b));
    let total = x.len() + y.len();
    if total == 0 {
        0.0
    } else {
        2.0 * x.intersection(&y).count() as f64 / total as f64
    }
}

fn main() {
    let texts: Vec<&str> = DOCS.iter().map(|(_, t)| *t).collect();
    let idf = idf(&texts);
    for q in [
        "can I return a gift card",
        "when do you open on sunday",
        "how much is express delivery",
    ] {
        println!("{q:?}");
        let qv = tfidf(q, &idf);
        for (id, text) in DOCS {
            let cos = cosine(&qv, &tfidf(text, &idf));
            println!(
                "  {id:>11}  cosine {cos:.3}  jaccard {:.3}  dice {:.3}",
                jaccard(q, text),
                dice(q, text)
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(pairs: &[(&str, f64)]) -> Vector {
        pairs.iter().map(|(t, w)| (t.to_string(), *w)).collect()
    }

    #[test]
    fn cosine_basics() {
        let a = v(&[("x", 1.0), ("y", 1.0)]);
        assert!((cosine(&a, &a) - 1.0).abs() < 1e-12);
        assert_eq!(cosine(&a, &v(&[("z", 3.0)])), 0.0);
        let scaled = v(&[("x", 5.0), ("y", 5.0)]);
        assert!(
            (cosine(&a, &scaled) - 1.0).abs() < 1e-12,
            "length doesn't matter"
        );
        assert_eq!(cosine(&a, &Vector::new()), 0.0, "empty is 0, not NaN");
    }

    #[test]
    fn dot_and_norm() {
        let a = v(&[("x", 3.0), ("y", 4.0)]);
        assert_eq!(norm(&a), 5.0);
        assert_eq!(dot(&a, &v(&[("y", 2.0), ("q", 9.0)])), 8.0);
    }

    #[test]
    fn overlap_measures() {
        assert!((jaccard("red apple", "green apple") - 1.0 / 3.0).abs() < 1e-12);
        assert_eq!(jaccard("", ""), 0.0);
        assert!((dice("red apple", "green apple") - 0.5).abs() < 1e-12);
    }

    #[test]
    fn dice_is_never_below_jaccard() {
        for (a, b) in [
            ("a b c", "b c d"),
            ("x", "y"),
            ("same words", "same words"),
            ("one", ""),
        ] {
            assert!(dice(a, b) >= jaccard(a, b), "{a:?} {b:?}");
        }
    }

    #[test]
    fn right_page_wins() {
        let texts: Vec<&str> = DOCS.iter().map(|(_, t)| *t).collect();
        let idf = idf(&texts);
        let q = tfidf("is the shop open on sunday", &idf);
        let best = DOCS
            .iter()
            .max_by(|a, b| cosine(&q, &tfidf(a.1, &idf)).total_cmp(&cosine(&q, &tfidf(b.1, &idf))))
            .unwrap();
        assert_eq!(best.0, "hours");
    }
}
