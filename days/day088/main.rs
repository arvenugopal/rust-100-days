// Day 088: Term frequency
// TF (how often a term is used here) x IDF (how rare it is across documents)
// = how much a term tells you about this document.
use std::collections::BTreeMap;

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

/// Exercise: the n highest weights, ties broken alphabetically.
pub fn top_terms(v: &Vector, n: usize) -> Vec<(String, f64)> {
    let mut items: Vec<(String, f64)> = v.iter().map(|(t, w)| (t.clone(), *w)).collect();
    items.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    items.truncate(n);
    items
}

fn main() {
    let texts: Vec<&str> = DOCS.iter().map(|(_, t)| *t).collect();
    let idf = idf(&texts);
    for term in ["rupee", "gift", "refund", "sunday"] {
        println!("idf({term}) = {:.3}", idf.get(term).copied().unwrap_or(0.0));
    }
    for (id, text) in DOCS {
        let top: Vec<String> = top_terms(&tfidf(text, &idf), 4)
            .into_iter()
            .map(|(t, w)| format!("{t} {w:.3}"))
            .collect();
        println!("{id:>11}: {}", top.join(", "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_and_tf() {
        let c = term_counts("Gift cards and more gift cards.");
        assert_eq!(c["gift"], 2);
        assert_eq!(c["card"], 2);
        let t = tf("gift gift card");
        assert!((t["gift"] - 2.0 / 3.0).abs() < 1e-12);
        assert!((t.values().sum::<f64>() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn rare_terms_have_higher_idf() {
        let idf = idf(&["apple banana", "apple cherry", "apple date"]);
        assert!(idf["banana"] > idf["apple"]);
        assert!(
            (idf["apple"] - 1.0).abs() < 1e-12,
            "in every doc: ln(4/4) + 1 = 1"
        );
    }

    #[test]
    fn tfidf_picks_the_telling_word() {
        let texts: Vec<&str> = DOCS.iter().map(|(_, t)| *t).collect();
        let idf = idf(&texts);
        let top = top_terms(&tfidf(DOCS[2].1, &idf), 1);
        assert!(["open", "pm", "am"].contains(&top[0].0.as_str()), "{top:?}");
    }

    #[test]
    fn top_terms_breaks_ties_by_name() {
        let mut v = Vector::new();
        v.insert("pear".into(), 0.5);
        v.insert("apple".into(), 0.5);
        v.insert("fig".into(), 0.9);
        let names: Vec<String> = top_terms(&v, 3).into_iter().map(|(t, _)| t).collect();
        assert_eq!(names, vec!["fig", "apple", "pear"]);
        assert!(top_terms(&v, 0).is_empty());
    }
}
