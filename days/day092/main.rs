// Day 092: Citation formatting
// Parse [n] and [n, m] markers, renumber them in order of first use, map them
// to sources, drop markers that point nowhere, and flag uncited sentences.

/// Stands in for Day 91's prompt sources: (chunk id, page title).
pub const SOURCES: [(&str, &str); 3] = [
    ("shipping#1", "Shipping"),
    ("membership#0", "Membership"),
    ("returns#2", "Returns policy"),
];

#[derive(Debug, Clone, PartialEq)]
pub struct Citation {
    pub number: usize, // as shown to the reader
    pub source_id: String,
    pub title: String,
}

/// Rewrites markers in order of first use; invalid numbers are removed.
pub fn format_answer(
    answer: &str,
    sources: &[(&str, &str)],
) -> (String, Vec<Citation>, Vec<usize>) {
    let mut out = String::new();
    let mut cited: Vec<Citation> = Vec::new();
    let mut invalid: Vec<usize> = Vec::new();
    let mut rest = answer;
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        let close = after.find(']');
        let numbers: Option<Vec<usize>> = close.and_then(|c| {
            after[..c]
                .split(',')
                .map(|n| n.trim().parse().ok())
                .collect()
        });
        let (Some(close), Some(numbers)) = (close, numbers) else {
            out.push_str(&rest[..open + 1]); // not a citation: keep the bracket
            rest = after;
            continue;
        };
        out.push_str(rest[..open].trim_end());
        let mut shown = Vec::new();
        for n in numbers {
            match sources.get(n.wrapping_sub(1)) {
                Some((id, title)) => {
                    let number = match cited.iter().find(|c| c.source_id == *id) {
                        Some(c) => c.number,
                        None => {
                            cited.push(Citation {
                                number: cited.len() + 1,
                                source_id: id.to_string(),
                                title: title.to_string(),
                            });
                            cited.len()
                        }
                    };
                    if !shown.contains(&number) {
                        shown.push(number);
                    }
                }
                None => invalid.push(n),
            }
        }
        if !shown.is_empty() {
            let list: Vec<String> = shown.iter().map(|n| n.to_string()).collect();
            out.push_str(&format!(" [{}]", list.join(", ")));
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    (out, cited, invalid)
}

pub fn render(answer: &str, sources: &[(&str, &str)]) -> String {
    let (text, cited, _) = format_answer(answer, sources);
    let refs: Vec<String> = cited
        .iter()
        .map(|c| format!("[{}] {} ({})", c.number, c.title, c.source_id))
        .collect();
    if refs.is_empty() {
        text
    } else {
        format!("{text}\n\nSources:\n{}", refs.join("\n"))
    }
}

/// Exercise: sentences with no [n], ignoring short courtesy ones.
pub fn uncited_sentences(answer: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut current = String::new();
    for ch in answer.chars() {
        current.push(ch);
        if matches!(ch, '.' | '!' | '?') {
            sentences.push(std::mem::take(&mut current));
        }
    }
    sentences.push(current);
    sentences
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s.split_whitespace().count() > 3 && !s.contains('['))
        .collect()
}

fn main() {
    let answer = "Members get free express delivery [2]. Without membership, express costs 120 rupees [1, 2]. \
                  Opened earphones cannot be returned [3]. Express usually arrives the next day [1]. \
                  Prices are the lowest in town [7]. Hope that helps!";
    println!("{}\n", render(answer, &SOURCES));
    let (text, _, invalid) = format_answer(answer, &SOURCES);
    println!("markers with no source: {invalid:?}");
    // check the cleaned text, so a sentence whose only marker was invalid is flagged too
    println!("sentences to check: {:?}", uncited_sentences(&text));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renumbers_in_order_of_use() {
        let (text, cited, invalid) = format_answer("A [3]. B [1]. C [3].", &SOURCES);
        assert_eq!(text, "A [1]. B [2]. C [1].");
        assert_eq!(
            cited
                .iter()
                .map(|c| c.source_id.as_str())
                .collect::<Vec<_>>(),
            vec!["returns#2", "shipping#1"]
        );
        assert!(invalid.is_empty());
    }

    #[test]
    fn grouped_markers() {
        let (text, cited, _) = format_answer("Both [2, 1] say so.", &SOURCES);
        assert_eq!(text, "Both [1, 2] say so.");
        assert_eq!(cited.len(), 2);
    }

    #[test]
    fn invalid_markers_removed_and_reported() {
        let (text, cited, invalid) = format_answer("Cheap [9]. Fast [0, 1].", &SOURCES);
        assert_eq!(text, "Cheap. Fast [1].");
        assert_eq!(invalid, vec![9, 0]);
        assert_eq!(cited.len(), 1);
    }

    #[test]
    fn plain_brackets_survive() {
        let (text, cited, _) = format_answer("Use the [Account] page [2].", &SOURCES);
        assert_eq!(text, "Use the [Account] page [1].");
        assert_eq!(cited[0].title, "Membership");
    }

    #[test]
    fn rendered_reference_list() {
        let r = render("Free over 500 rupees [1].", &SOURCES);
        assert!(r.ends_with("Sources:\n[1] Shipping (shipping#1)"));
        assert_eq!(render("No sources here.", &SOURCES), "No sources here.");
    }

    #[test]
    fn uncited_sentences_flagged() {
        let a = "Express costs 120 rupees [1]. Our prices are the best anywhere. Thanks a lot!";
        assert_eq!(
            uncited_sentences(a),
            vec!["Our prices are the best anywhere."]
        );
    }
}
