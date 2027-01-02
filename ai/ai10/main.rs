// AI 10: Batching and Padding
// Pad short sentences with <pad> (id 0) so a batch is a rectangle, and keep a
// mask of 1s (real tokens) and 0s (padding) so later steps can ignore filler.

use std::collections::HashMap;

pub const PAD: usize = 0;

pub const SENTENCES: [&str; 8] = [
    "Great food and friendly staff",
    "Tasty food",
    "The room was clean and quiet with a lovely view",
    "Slow service",
    "The soup was cold and bland",
    "Rude driver",
    "Late delivery and a broken box and no reply",
    "Fast delivery",
];

/// Give each new word the next id, starting at 2 (0 = <pad>, 1 = <unk>).
pub fn encode_all(texts: &[&str]) -> Vec<Vec<usize>> {
    let mut ids: HashMap<String, usize> = HashMap::new();
    texts
        .iter()
        .map(|t| {
            t.to_lowercase()
                .split_whitespace()
                .map(|w| {
                    let next = ids.len() + 2;
                    *ids.entry(w.to_string()).or_insert(next)
                })
                .collect()
        })
        .collect()
}

/// Exercise: fit `ids` to exactly `len` tokens; mask marks real tokens with 1.
pub fn pad_or_truncate(ids: &[usize], len: usize) -> (Vec<usize>, Vec<u8>) {
    let keep = ids.len().min(len);
    let mut row = ids[..keep].to_vec();
    let mut mask = vec![1; keep];
    row.resize(len, PAD);
    mask.resize(len, 0);
    (row, mask)
}

pub struct Batch {
    pub ids: Vec<Vec<usize>>,
    pub mask: Vec<Vec<u8>>,
}

/// Pad every sentence to the longest one in this batch.
pub fn pad_batch(seqs: &[Vec<usize>]) -> Batch {
    let longest = seqs.iter().map(Vec::len).max().unwrap_or(0);
    let (ids, mask) = seqs.iter().map(|s| pad_or_truncate(s, longest)).unzip();
    Batch { ids, mask }
}

/// Split into groups of `size`; the last group may be smaller.
pub fn batches(items: &[Vec<usize>], size: usize) -> Vec<Batch> {
    items.chunks(size.max(1)).map(pad_batch).collect()
}

/// Sort by length first so each batch holds similar lengths.
pub fn bucketed(items: &[Vec<usize>], size: usize) -> Vec<Batch> {
    let mut sorted = items.to_vec();
    sorted.sort_by_key(Vec::len);
    batches(&sorted, size)
}

/// Share of all positions in these batches that are padding.
pub fn padding_share(all: &[Batch]) -> f64 {
    let (mut pads, mut total) = (0usize, 0usize);
    for b in all {
        for m in &b.mask {
            pads += m.iter().filter(|&&x| x == 0).count();
            total += m.len();
        }
    }
    if total == 0 {
        0.0
    } else {
        pads as f64 / total as f64
    }
}

/// Share of sentences that a maximum length would cut.
pub fn truncated_share(items: &[Vec<usize>], max_len: usize) -> f64 {
    let cut = items.iter().filter(|s| s.len() > max_len).count();
    cut as f64 / items.len().max(1) as f64
}

fn main() {
    let encoded = encode_all(&SENTENCES);
    let first = pad_batch(&encoded[..3]);
    println!("first batch of 3, padded to the longest:");
    for (row, mask) in first.ids.iter().zip(&first.mask) {
        println!("  {row:?}\n  {mask:?}");
    }

    let plain = batches(&encoded, 4);
    let sorted = bucketed(&encoded, 4);
    println!(
        "padding in plain batches:    {:.0}%",
        100.0 * padding_share(&plain)
    );
    println!(
        "padding in bucketed batches: {:.0}%",
        100.0 * padding_share(&sorted)
    );
    println!(
        "max length 6 would cut {:.0}% of sentences",
        100.0 * truncated_share(&encoded, 6)
    );
    println!("fixed length 6: {:?}", pad_or_truncate(&encoded[2], 6));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pads_truncates_and_masks() {
        assert_eq!(
            pad_or_truncate(&[7, 3], 4),
            (vec![7, 3, 0, 0], vec![1, 1, 0, 0])
        );
        assert_eq!(
            pad_or_truncate(&[1, 2, 3, 4, 5], 3),
            (vec![1, 2, 3], vec![1, 1, 1])
        );
        assert_eq!(pad_or_truncate(&[], 2), (vec![0, 0], vec![0, 0]));
    }

    #[test]
    fn batch_is_a_rectangle() {
        let b = pad_batch(&[vec![5, 6, 7], vec![8]]);
        assert!(b.ids.iter().all(|r| r.len() == 3));
        assert_eq!(b.mask[1], vec![1, 0, 0]);
        assert!(pad_batch(&[]).ids.is_empty());
    }

    #[test]
    fn last_batch_can_be_smaller() {
        let items: Vec<Vec<usize>> = (0..5).map(|i| vec![i + 2]).collect();
        let sizes: Vec<usize> = batches(&items, 2).iter().map(|b| b.ids.len()).collect();
        assert_eq!(sizes, vec![2, 2, 1]);
    }

    #[test]
    fn bucketing_reduces_padding() {
        let encoded = encode_all(&SENTENCES);
        assert!(padding_share(&bucketed(&encoded, 4)) < padding_share(&batches(&encoded, 4)));
    }

    #[test]
    fn encoding_reuses_ids() {
        let e = encode_all(&["a b", "b a c"]);
        assert_eq!(e, vec![vec![2, 3], vec![3, 2, 4]]);
        assert_eq!(truncated_share(&e, 2), 0.5);
    }
}
