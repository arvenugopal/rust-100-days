//! Capstone 3: a small RAG retriever with no external crates.
//!
//! Pipeline: split documents into overlapping word chunks, turn each chunk into a
//! term-frequency vector (lowercased, punctuation and stopwords removed), score
//! chunks against the query with cosine similarity, keep the top k, and build a
//! grounded prompt that cites where each chunk came from.

use std::collections::HashMap;

const STOPWORDS: &[&str] = &[
    "a", "an", "and", "are", "as", "at", "be", "by", "does", "for", "from", "how", "in", "is",
    "it", "of", "on", "or", "the", "to", "what", "when", "which", "with",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Chunk {
    pub doc_id: String,
    pub index: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub chunk: Chunk,
    pub score: f64,
}

/// Split text into chunks of at most `size` words, each sharing `overlap` words
/// with the one before it, so a fact on a boundary is not cut in half.
pub fn chunk_words(doc_id: &str, text: &str, size: usize, overlap: usize) -> Vec<Chunk> {
    assert!(
        size > 0 && overlap < size,
        "need size > 0 and overlap < size"
    );
    let words: Vec<&str> = text.split_whitespace().collect();
    let step = size - overlap;
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < words.len() {
        let end = (start + size).min(words.len());
        chunks.push(Chunk {
            doc_id: doc_id.to_string(),
            index: chunks.len(),
            text: words[start..end].join(" "),
        });
        if end == words.len() {
            break;
        }
        start += step;
    }
    chunks
}

/// Lowercase, split on anything that is not a letter or digit, drop stopwords.
pub fn tokenize(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(str::to_lowercase)
        .filter(|t| !STOPWORDS.contains(&t.as_str()))
        .collect()
}

pub fn term_frequencies(text: &str) -> HashMap<String, f64> {
    let mut tf = HashMap::new();
    for token in tokenize(text) {
        *tf.entry(token).or_insert(0.0) += 1.0;
    }
    tf
}

pub fn cosine(a: &HashMap<String, f64>, b: &HashMap<String, f64>) -> f64 {
    let dot: f64 = a
        .iter()
        .filter_map(|(term, x)| b.get(term).map(|y| x * y))
        .sum();
    let norm = |v: &HashMap<String, f64>| v.values().map(|x| x * x).sum::<f64>().sqrt();
    let (na, nb) = (norm(a), norm(b));
    if na == 0.0 || nb == 0.0 {
        0.0
    } else {
        dot / (na * nb)
    }
}

pub struct Index {
    chunks: Vec<(Chunk, HashMap<String, f64>)>,
}

impl Index {
    pub fn build(docs: &[(&str, &str)], size: usize, overlap: usize) -> Self {
        let chunks = docs
            .iter()
            .flat_map(|(id, text)| chunk_words(id, text, size, overlap))
            .map(|c| {
                let tf = term_frequencies(&c.text);
                (c, tf)
            })
            .collect();
        Index { chunks }
    }

    /// Best `k` chunks with a score above `min_score`, highest first.
    pub fn search(&self, query: &str, k: usize, min_score: f64) -> Vec<Hit> {
        let q = term_frequencies(query);
        let mut hits: Vec<Hit> = self
            .chunks
            .iter()
            .map(|(chunk, tf)| Hit {
                chunk: chunk.clone(),
                score: cosine(&q, tf),
            })
            .filter(|h| h.score > min_score)
            .collect();
        hits.sort_by(|a, b| b.score.total_cmp(&a.score));
        hits.truncate(k);
        hits
    }
}

/// Prompt for the LLM: answer only from the numbered sources, cite them, or say you don't know.
pub fn grounded_prompt(question: &str, hits: &[Hit]) -> String {
    if hits.is_empty() {
        return format!("Question: {question}\nNo relevant context found. Answer: I don't know.");
    }
    let mut prompt = String::from(
        "Answer using only the sources below. Cite sources like [1]. If they do not answer the question, say you don't know.\n\n",
    );
    for (i, h) in hits.iter().enumerate() {
        prompt.push_str(&format!(
            "[{}] ({}#{}) {}\n",
            i + 1,
            h.chunk.doc_id,
            h.chunk.index,
            h.chunk.text
        ));
    }
    prompt.push_str(&format!("\nQuestion: {question}"));
    prompt
}

fn main() {
    let docs = [
        ("rust.md", "Rust ownership guarantees memory safety without a garbage collector. The borrow checker enforces one mutable reference or many shared references at a time."),
        ("mcp.md", "MCP uses JSON-RPC 2.0 over stdio for tool discovery and execution. A client calls tools/list to discover tools and tools/call to run one."),
        ("rag.md", "RAG grounds LLM answers using retrieved document chunks. Chunks are ranked by similarity to the question and passed to the model as context."),
    ];
    let index = Index::build(&docs, 20, 5);
    let question = "How does MCP discover tools?";
    let hits = index.search(question, 2, 0.05);
    for h in &hits {
        println!("{:.3}  {}#{}", h.score, h.chunk.doc_id, h.chunk.index);
    }
    println!("\n{}", grounded_prompt(question, &hits));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tf(pairs: &[(&str, f64)]) -> HashMap<String, f64> {
        pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[test]
    fn chunks_overlap_and_cover_every_word() {
        let chunks = chunk_words("d", "one two three four five six seven", 3, 1);
        let texts: Vec<&str> = chunks.iter().map(|c| c.text.as_str()).collect();
        assert_eq!(
            texts,
            ["one two three", "three four five", "five six seven"]
        );
        assert_eq!(chunks[2].index, 2);
        assert!(chunk_words("d", "   ", 3, 1).is_empty());
    }

    #[test]
    fn tokenizer_ignores_case_punctuation_and_stopwords() {
        assert_eq!(tokenize("How does MCP work?"), ["mcp", "work"]);
        assert_eq!(
            tokenize("stdio, STDIO; Stdio."),
            ["stdio", "stdio", "stdio"]
        );
    }

    #[test]
    fn cosine_basics() {
        let a = tf(&[("rust", 1.0), ("safety", 1.0)]);
        assert!((cosine(&a, &a) - 1.0).abs() < 1e-9);
        assert_eq!(cosine(&a, &tf(&[("python", 1.0)])), 0.0);
        assert_eq!(cosine(&a, &HashMap::new()), 0.0);
        let half = cosine(&tf(&[("x", 1.0)]), &tf(&[("x", 1.0), ("y", 1.0)]));
        assert!((half - 1.0 / 2f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn retrieval_matches_despite_case_and_punctuation() {
        let docs = [
            ("rust.md", "Rust ownership guarantees memory safety."),
            ("mcp.md", "MCP uses JSON-RPC 2.0 over stdio."),
        ];
        let index = Index::build(&docs, 50, 0);
        let hits = index.search("How does mcp talk over STDIO?", 1, 0.0);
        assert_eq!(hits[0].chunk.doc_id, "mcp.md");
    }

    #[test]
    fn top_k_is_ranked_and_limited() {
        let docs = [
            ("a", "tokio async runtime"),
            ("b", "tokio async runtime channels timeouts"),
            ("c", "garden flowers"),
        ];
        let hits = Index::build(&docs, 50, 0).search("tokio async runtime", 5, 0.0);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].chunk.doc_id, "a");
        assert!(hits[0].score >= hits[1].score);
    }

    #[test]
    fn prompt_cites_sources_or_admits_no_context() {
        let docs = [("mcp.md", "MCP uses JSON-RPC 2.0 over stdio.")];
        let hits = Index::build(&docs, 50, 0).search("mcp stdio", 3, 0.0);
        let prompt = grounded_prompt("mcp stdio?", &hits);
        assert!(prompt.contains("[1] (mcp.md#0)"));
        assert!(grounded_prompt("anything?", &[]).contains("I don't know"));
    }
}
