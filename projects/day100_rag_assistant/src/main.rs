use std::collections::HashSet;

pub fn score_overlap(query: &str, doc: &str) -> usize {
    let q_words: HashSet<&str> = query.split_whitespace().collect();
    let d_words: HashSet<&str> = doc.split_whitespace().collect();
    q_words.intersection(&d_words).count()
}

pub fn retrieve_best<'a>(query: &str, docs: &'a [&'a str]) -> Option<&'a str> {
    docs.iter()
        .copied()
        .max_by_key(|doc| score_overlap(query, doc))
        .filter(|doc| score_overlap(query, doc) > 0)
}

fn main() {
    let docs = [
        "Rust ownership guarantees memory safety without a garbage collector.",
        "MCP uses JSON-RPC 2.0 over stdio for tool discovery and execution.",
        "RAG grounds LLM answers using retrieved document chunks.",
    ];
    let query = "How does MCP work?";
    match retrieve_best(query, &docs) {
        Some(ctx) => println!("Query: {query}\nGrounded Context: {ctx}"),
        None => println!("No relevant context found."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retrieves_matching_chunk() {
        let docs = [
            "Rust ownership guarantees memory safety.",
            "MCP uses JSON-RPC 2.0 over stdio.",
        ];
        let hit = retrieve_best("MCP stdio", &docs);
        assert_eq!(hit, Some("MCP uses JSON-RPC 2.0 over stdio."));
    }
}
