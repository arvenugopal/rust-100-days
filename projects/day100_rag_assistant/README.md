# Capstone 3: RAG Knowledge Assistant

Retrieval for grounded answers, written with the standard library only.

## Pipeline
1. **Chunking:** `chunk_words` splits each document into chunks of N words with an overlap, so a fact on a boundary still lands whole in one chunk.
2. **Tokenizing:** lowercase, split on anything that isn't a letter or digit, drop stopwords. "MCP", "mcp," and "Mcp?" all become `mcp`.
3. **Vectors:** term-frequency map per chunk.
4. **Scoring:** cosine similarity between the query vector and each chunk.
5. **Top-k:** keep the best k chunks above a minimum score.
6. **Grounded prompt:** numbered sources with `doc#chunk` citations, and an explicit "I don't know" when nothing matched.

## Run
```bash
cargo test -p day100_rag_assistant
cargo run -p day100_rag_assistant
```

## Next steps
Replace term frequency with TF-IDF or embeddings from a model; the `Index::search` interface stays the same.
