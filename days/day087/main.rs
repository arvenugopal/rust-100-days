// Day 087: Stopword filtering
// Text -> lowercase words -> drop stopwords -> simple stems. Apply the same
// steps to documents and questions so they match.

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

fn main() {
    let question = "How do I return opened earphones, and when will my refund arrive?";
    println!("tokens: {:?}", tokens(question));
    println!("terms:  {:?}", terms(question));

    let doc = "Refunds go back to the card you paid with within 5 working days.";
    println!("doc terms: {:?}", terms(doc));

    for w in [
        "rupees",
        "boxes",
        "returns",
        "returned",
        "returning",
        "deliveries",
        "policies",
        "series",
        "bus",
        "is",
        "glass",
    ] {
        println!("{w:>10} -> {}", stem(w));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stopword_list_is_sorted() {
        let mut sorted = STOPWORDS;
        sorted.sort();
        assert_eq!(sorted, STOPWORDS, "binary_search needs a sorted list");
        assert!(is_stopword("the") && !is_stopword("refund"));
    }

    #[test]
    fn tokens_split_and_lowercase() {
        assert_eq!(
            tokens("Free-delivery, over 500!"),
            vec!["free", "delivery", "over", "500"]
        );
        assert!(tokens("  ...  ").is_empty());
    }

    #[test]
    fn forms_share_a_stem() {
        assert_eq!(stem("returns"), "return");
        assert_eq!(stem("returned"), stem("returning"));
        assert_eq!(stem("bus"), "bus");
        assert_eq!(stem("glass"), "glass");
        assert_eq!(stem("30"), "30");
        assert_eq!(stem("rupees"), "rupee");
        assert_eq!(stem("boxes"), "box");
        assert_eq!(stem("watches"), "watch");
    }

    #[test]
    fn question_and_doc_meet() {
        let q = terms("Can I return my gift card?");
        assert_eq!(q, vec!["return", "gift", "card"]);
        let d = terms("Gift cards cannot be returned.");
        assert!(q.iter().all(|t| d.contains(t)), "{q:?} vs {d:?}");
    }

    #[test]
    fn ies_rule() {
        assert_eq!(stem("deliveries"), "delivery");
        assert_eq!(stem("policies"), "policy");
        assert_eq!(stem("series"), "series");
        assert_eq!(stem("ties"), "tie", "too short for the -ies rule");
    }
}
