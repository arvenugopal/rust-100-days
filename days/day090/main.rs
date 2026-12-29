// Day 090: Top-K retrieval
// Score every chunk, keep the best k above a minimum, in a stable order, with
// an optional cap per document so one page doesn't fill every slot.
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BinaryHeap};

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

pub fn cosine(a: &Vector, b: &Vector) -> f64 {
    let dot: f64 = a.iter().filter_map(|(t, w)| b.get(t).map(|v| w * v)).sum();
    let norms = a.values().map(|w| w * w).sum::<f64>().sqrt()
        * b.values().map(|w| w * w).sum::<f64>().sqrt();
    if norms == 0.0 {
        0.0
    } else {
        dot / norms + 0.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Chunk {
    pub id: String, // "doc#n"
    pub doc: String,
    pub text: String,
}

/// Word windows with overlap (Day 86).
pub fn chunk_words(doc: &str, text: &str, size: usize, overlap: usize) -> Vec<Chunk> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let step = size.saturating_sub(overlap).max(1);
    let mut out = Vec::new();
    let mut start = 0;
    while start < words.len() {
        let end = (start + size).min(words.len());
        out.push(Chunk {
            id: format!("{doc}#{}", out.len()),
            doc: doc.into(),
            text: words[start..end].join(" "),
        });
        if end == words.len() {
            break;
        }
        start += step;
    }
    out
}

pub struct Index {
    pub chunks: Vec<Chunk>,
    idf: Vector,
    vectors: Vec<Vector>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub chunk: usize,
    pub score: f64,
}

impl Index {
    pub fn build(docs: &[(&str, &str)], size: usize, overlap: usize) -> Index {
        let chunks: Vec<Chunk> = docs
            .iter()
            .flat_map(|(d, t)| chunk_words(d, t, size, overlap))
            .collect();
        let texts: Vec<&str> = chunks.iter().map(|c| c.text.as_str()).collect();
        let idf = idf(&texts);
        let vectors = chunks.iter().map(|c| tfidf(&c.text, &idf)).collect();
        Index {
            chunks,
            idf,
            vectors,
        }
    }

    /// Every chunk's score for the query, best first.
    pub fn scores(&self, query: &str) -> Vec<Hit> {
        let q = tfidf(query, &self.idf);
        let mut hits: Vec<Hit> = self
            .vectors
            .iter()
            .enumerate()
            .map(|(i, v)| Hit {
                chunk: i,
                score: cosine(&q, v),
            })
            .collect();
        hits.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.chunk.cmp(&b.chunk)));
        hits
    }
}

/// f64 with a total order, so it can live in a BinaryHeap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Score(pub f64, pub usize);

impl Eq for Score {}
impl PartialOrd for Score {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Score {
    // higher score is greater; on a tie the lower chunk number is greater
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0).then(other.1.cmp(&self.1))
    }
}

pub fn top_k(index: &Index, query: &str, k: usize, min_score: f64) -> Vec<Hit> {
    let mut heap: BinaryHeap<Reverse<Score>> = BinaryHeap::new(); // smallest on top
    for hit in index.scores(query) {
        if hit.score < min_score || k == 0 {
            continue;
        }
        heap.push(Reverse(Score(hit.score, hit.chunk)));
        if heap.len() > k {
            heap.pop(); // drop the weakest
        }
    }
    let mut best: Vec<Score> = heap.into_iter().map(|Reverse(s)| s).collect();
    best.sort_by(|a, b| b.cmp(a));
    best.into_iter()
        .map(|Score(score, chunk)| Hit { chunk, score })
        .collect()
}

/// Exercise: at most per_doc hits from any one document.
pub fn top_k_per_doc(
    index: &Index,
    query: &str,
    k: usize,
    min_score: f64,
    per_doc: usize,
) -> Vec<Hit> {
    let mut taken: BTreeMap<&str, usize> = BTreeMap::new();
    let mut out = Vec::new();
    for hit in index.scores(query) {
        if out.len() == k || hit.score < min_score {
            break; // scores are sorted, so nothing later can qualify
        }
        let n = taken
            .entry(index.chunks[hit.chunk].doc.as_str())
            .or_insert(0);
        if *n < per_doc {
            *n += 1;
            out.push(hit);
        }
    }
    out
}

fn main() {
    let index = Index::build(&DOCS, 16, 4);
    println!(
        "{} chunks from {} documents",
        index.chunks.len(),
        DOCS.len()
    );
    for q in [
        "how long do refunds take",
        "express delivery price for members",
        "do you sell bicycles",
    ] {
        println!("{q:?}");
        let hits = top_k(&index, q, 3, 0.1);
        if hits.is_empty() {
            println!("  nothing relevant");
        }
        for h in hits {
            let c = &index.chunks[h.chunk];
            println!("  {:.3} {:<13} {}", h.score, c.id, c.text);
        }
    }
    let spread = top_k_per_doc(&index, "delivery", 3, 0.05, 1);
    let docs: Vec<&str> = spread
        .iter()
        .map(|h| index.chunks[h.chunk].doc.as_str())
        .collect();
    println!("one per document for \"delivery\": {docs:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> Index {
        Index::build(&DOCS, 16, 4)
    }

    #[test]
    fn best_first_and_k_respected() {
        let idx = index();
        let hits = top_k(&idx, "gift card valid for one year", 2, 0.0);
        assert_eq!(hits.len(), 2);
        assert!(hits[0].score >= hits[1].score);
        assert_eq!(idx.chunks[hits[0].chunk].doc, "gift-cards");
    }

    #[test]
    fn heap_matches_full_sort() {
        let idx = index();
        for q in ["refund card", "sunday hours", "membership cancel"] {
            let full: Vec<usize> = idx
                .scores(q)
                .into_iter()
                .filter(|h| h.score >= 0.05)
                .take(4)
                .map(|h| h.chunk)
                .collect();
            let heap: Vec<usize> = top_k(&idx, q, 4, 0.05)
                .into_iter()
                .map(|h| h.chunk)
                .collect();
            assert_eq!(full, heap, "{q}");
        }
    }

    #[test]
    fn min_score_can_return_nothing() {
        assert!(top_k(&index(), "bicycle repair", 3, 0.1).is_empty());
        assert!(top_k(&index(), "refund", 0, 0.0).is_empty());
    }

    #[test]
    fn same_query_same_order() {
        let idx = index();
        assert_eq!(
            top_k(&idx, "order delivery", 5, 0.0),
            top_k(&idx, "order delivery", 5, 0.0)
        );
    }

    #[test]
    fn per_doc_cap() {
        let idx = index();
        let hits = top_k_per_doc(&idx, "delivery order rupees", 4, 0.0, 1);
        let mut docs: Vec<&str> = hits
            .iter()
            .map(|h| idx.chunks[h.chunk].doc.as_str())
            .collect();
        let n = docs.len();
        docs.sort();
        docs.dedup();
        assert_eq!(docs.len(), n, "all from different documents");
    }
}
