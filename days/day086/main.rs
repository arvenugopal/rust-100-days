// Day 086: Document chunking
// Cut documents into word windows with overlap (or whole sentences up to a
// limit) and keep where each chunk came from.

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

#[derive(Debug, Clone, PartialEq)]
pub struct Chunk {
    pub doc: String,
    pub index: usize,
    pub start_word: usize,
    pub text: String,
}

pub fn chunk_words(
    doc: &str,
    text: &str,
    size: usize,
    overlap: usize,
) -> Result<Vec<Chunk>, String> {
    if size == 0 || overlap >= size {
        return Err(format!(
            "need size > overlap, got size {size} and overlap {overlap}"
        ));
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let step = size - overlap;
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < words.len() {
        let end = (start + size).min(words.len());
        chunks.push(Chunk {
            doc: doc.to_string(),
            index: chunks.len(),
            start_word: start,
            text: words[start..end].join(" "),
        });
        if end == words.len() {
            break;
        }
        start += step;
    }
    Ok(chunks)
}

pub fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
        if word.ends_with(['.', '?', '!']) {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// Whole sentences per chunk, never more than max_words (exercise: long sentences are split).
pub fn chunk_sentences(doc: &str, text: &str, max_words: usize) -> Vec<Chunk> {
    let mut pieces: Vec<String> = Vec::new();
    for s in sentences(text) {
        if s.split_whitespace().count() > max_words {
            let parts = chunk_words(doc, &s, max_words.max(1), 0).unwrap_or_default();
            pieces.extend(parts.into_iter().map(|c| c.text));
        } else {
            pieces.push(s);
        }
    }
    let mut chunks: Vec<Chunk> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut start_word = 0;
    let mut word_pos = 0;
    for piece in pieces {
        let n = piece.split_whitespace().count();
        let current_len: usize = current.iter().map(|p| p.split_whitespace().count()).sum();
        if current_len + n > max_words && !current.is_empty() {
            chunks.push(Chunk {
                doc: doc.into(),
                index: chunks.len(),
                start_word,
                text: current.join(" "),
            });
            current.clear();
            start_word = word_pos;
        }
        current.push(piece);
        word_pos += n;
    }
    if !current.is_empty() {
        chunks.push(Chunk {
            doc: doc.into(),
            index: chunks.len(),
            start_word,
            text: current.join(" "),
        });
    }
    chunks
}

fn main() {
    let (id, text) = DOCS[0];
    println!("{id}: {} words", text.split_whitespace().count());
    for c in chunk_words(id, text, 20, 5).unwrap() {
        println!("  [{} from word {}] {}", c.index, c.start_word, c.text);
    }
    println!("by sentence, at most 25 words:");
    for c in chunk_sentences(id, text, 25) {
        println!(
            "  [{}] ({} words) {}",
            c.index,
            c.text.split_whitespace().count(),
            c.text
        );
    }
    let total: usize = DOCS
        .iter()
        .map(|(d, t)| chunk_words(d, t, 20, 5).unwrap().len())
        .sum();
    println!(
        "all {} documents give {total} word-window chunks",
        DOCS.len()
    );
    println!("{:?}", chunk_words("x", "a b c", 3, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_overlap() {
        let c = chunk_words("d", "a b c d e f g", 3, 1).unwrap();
        let texts: Vec<&str> = c.iter().map(|c| c.text.as_str()).collect();
        assert_eq!(texts, vec!["a b c", "c d e", "e f g"]);
        assert_eq!(c[2].start_word, 4);
        assert_eq!(c[1].index, 1);
    }

    #[test]
    fn short_text_is_one_chunk_and_empty_is_none() {
        assert_eq!(chunk_words("d", "one two", 10, 2).unwrap().len(), 1);
        assert!(chunk_words("d", "   ", 10, 2).unwrap().is_empty());
        assert!(chunk_words("d", "x", 2, 2).is_err());
    }

    #[test]
    fn every_word_is_covered() {
        for (id, text) in DOCS {
            let chunks = chunk_words(id, text, 12, 4).unwrap();
            let last = chunks.last().unwrap();
            assert!(text.ends_with(last.text.split(' ').next_back().unwrap()));
            assert!(chunks
                .iter()
                .all(|c| c.text.split_whitespace().count() <= 12));
        }
    }

    #[test]
    fn sentence_chunks_keep_sentences_whole() {
        let c = chunk_sentences("d", "One two three. Four five. Six seven eight nine.", 5);
        let texts: Vec<&str> = c.iter().map(|c| c.text.as_str()).collect();
        assert_eq!(
            texts,
            vec!["One two three. Four five.", "Six seven eight nine."]
        );
        assert_eq!(c[1].start_word, 5);
    }

    #[test]
    fn long_sentence_is_split() {
        let c = chunk_sentences("d", "a b c d e f g h. Short one.", 3);
        assert!(
            c.iter().all(|c| c.text.split_whitespace().count() <= 3),
            "{c:?}"
        );
        assert_eq!(
            c.iter()
                .map(|c| c.text.split_whitespace().count())
                .sum::<usize>(),
            10
        );
    }
}
