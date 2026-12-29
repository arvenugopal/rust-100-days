// Day 049: Arc<T> thread-safe sharing
// Arc is a reference-counted pointer whose count is atomic, so clones can live
// in different threads. It gives shared read access; add Mutex or atomics to write.
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;

/// Index ranges that split `len` items into `parts` nearly equal chunks.
pub fn chunks(len: usize, parts: usize) -> Vec<(usize, usize)> {
    let parts = parts.max(1);
    let size = len.div_ceil(parts).max(1);
    (0..len)
        .step_by(size)
        .map(|s| (s, (s + size).min(len)))
        .collect()
}

/// Counts words in all lines, one thread per chunk, sharing the lines through Arc.
pub fn word_counts_parallel(lines: Arc<Vec<String>>, threads: usize) -> (usize, u64) {
    let processed = Arc::new(AtomicU64::new(0));
    let mut handles = Vec::new();
    for (start, end) in chunks(lines.len(), threads) {
        let lines = Arc::clone(&lines);
        let processed = Arc::clone(&processed);
        handles.push(thread::spawn(move || {
            let mut words = 0;
            for line in &lines[start..end] {
                words += line.split_whitespace().count();
                processed.fetch_add(1, Ordering::Relaxed);
            }
            words
        }));
    }
    let total = handles.into_iter().map(|h| h.join().unwrap()).sum();
    (total, processed.load(Ordering::Relaxed))
}

/// Exercise: longest line length, found in parallel.
pub fn longest_line_parallel(lines: Arc<Vec<String>>, threads: usize) -> usize {
    let handles: Vec<_> = chunks(lines.len(), threads)
        .into_iter()
        .map(|(start, end)| {
            let lines = Arc::clone(&lines);
            thread::spawn(move || lines[start..end].iter().map(|l| l.len()).max().unwrap_or(0))
        })
        .collect();
    handles
        .into_iter()
        .map(|h| h.join().unwrap())
        .max()
        .unwrap_or(0)
}

fn main() {
    let lines: Vec<String> = [
        "the quick brown fox",
        "jumps over",
        "the lazy dog",
        "rust makes threads safe",
        "arc shares data",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let lines = Arc::new(lines);

    println!("chunks for 5 lines, 2 threads: {:?}", chunks(5, 2));
    let (words, processed) = word_counts_parallel(Arc::clone(&lines), 3);
    println!("{words} words in {processed} lines");
    println!(
        "longest line: {}",
        longest_line_parallel(Arc::clone(&lines), 2)
    );
    println!(
        "strong count after threads finished: {}",
        Arc::strong_count(&lines)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(n: usize) -> Arc<Vec<String>> {
        Arc::new((0..n).map(|i| "word ".repeat(i % 4 + 1)).collect())
    }

    #[test]
    fn chunks_cover_everything() {
        assert_eq!(chunks(10, 3), vec![(0, 4), (4, 8), (8, 10)]);
        assert_eq!(chunks(2, 5), vec![(0, 1), (1, 2)]);
        assert!(chunks(0, 4).is_empty());
    }

    #[test]
    fn parallel_count_matches_serial() {
        let lines = sample(100);
        let serial: usize = lines.iter().map(|l| l.split_whitespace().count()).sum();
        for threads in [1, 3, 8] {
            assert_eq!(
                word_counts_parallel(Arc::clone(&lines), threads),
                (serial, 100)
            );
        }
    }

    #[test]
    fn longest_line() {
        let lines = Arc::new(vec!["a".to_string(), "abcd".into(), "ab".into()]);
        assert_eq!(longest_line_parallel(Arc::clone(&lines), 2), 4);
        assert_eq!(longest_line_parallel(Arc::new(vec![]), 2), 0);
    }

    #[test]
    fn clones_are_dropped_after_join() {
        let lines = sample(10);
        word_counts_parallel(Arc::clone(&lines), 4);
        assert_eq!(Arc::strong_count(&lines), 1);
    }
}
