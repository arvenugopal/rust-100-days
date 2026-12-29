// Day 072: Token counting & budgets
// Estimate tokens, keep room for the reply, drop the oldest messages first,
// and cut long text at a word boundary with a clear marker.

/// Rough token estimate: the larger of (words + punctuation) and chars / 4.
pub fn estimate_tokens(text: &str) -> usize {
    let words = text.split_whitespace().count();
    let punct = text.chars().filter(|c| c.is_ascii_punctuation()).count();
    let by_chars = text.chars().count().div_ceil(4);
    (words + punct).max(by_chars)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Msg {
    pub role: &'static str,
    pub text: String,
}

pub fn msg(role: &'static str, text: &str) -> Msg {
    Msg {
        role,
        text: text.to_string(),
    }
}

/// Each message also costs a few tokens of overhead for its role and framing.
pub fn msg_tokens(m: &Msg) -> usize {
    estimate_tokens(&m.text) + 4
}

/// Keeps the system message (first) and the newest messages that fit.
pub fn fit_history(
    history: &[Msg],
    limit: usize,
    reserve_for_answer: usize,
) -> Result<Vec<Msg>, String> {
    let budget = limit
        .checked_sub(reserve_for_answer)
        .ok_or("reserve is bigger than the limit")?;
    let (system, rest) = match history.split_first() {
        Some((first, rest)) if first.role == "system" => (Some(first), rest),
        _ => (None, history),
    };
    let mut used = system.map(msg_tokens).unwrap_or(0);
    if used > budget {
        return Err("the system message alone is over budget".into());
    }
    let mut kept: Vec<Msg> = Vec::new();
    for m in rest.iter().rev() {
        let t = msg_tokens(m);
        if used + t > budget {
            break; // everything older than this is dropped too
        }
        used += t;
        kept.push(m.clone());
    }
    kept.reverse();
    if let Some(s) = system {
        kept.insert(0, s.clone());
    }
    Ok(kept)
}

/// Cuts text to fit `max_tokens`, at a word boundary, marking the cut.
pub fn truncate_to(text: &str, max_tokens: usize) -> String {
    if estimate_tokens(text) <= max_tokens {
        return text.to_string();
    }
    let marker = " [cut]";
    let room = max_tokens.saturating_sub(estimate_tokens(marker));
    let mut out = String::new();
    for word in text.split_whitespace() {
        let candidate = if out.is_empty() {
            word.to_string()
        } else {
            format!("{out} {word}")
        };
        if estimate_tokens(&candidate) > room {
            break;
        }
        out = candidate;
    }
    out + marker
}

/// Price in cents for a call, from rates in cents per million tokens.
pub fn cost_cents(input: usize, output: usize, in_rate: u64, out_rate: u64) -> f64 {
    (input as u64 * in_rate + output as u64 * out_rate) as f64 / 1_000_000.0
}

/// Exercise: split into word-boundary chunks that each fit the budget.
pub fn split_into_chunks(text: &str, max_tokens: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };
        if estimate_tokens(&candidate) > max_tokens && !current.is_empty() {
            chunks.push(std::mem::take(&mut current));
            current = word.to_string();
        } else {
            current = candidate;
        }
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

fn main() {
    let text = "Rust gives you speed, memory safety and fearless concurrency.";
    println!("{:?} -> about {} tokens", text, estimate_tokens(text));

    let history = vec![
        msg("system", "You help customers of a small bookshop."),
        msg("user", "Do you have The Hobbit?"),
        msg("assistant", "Yes, we have two copies in paperback."),
        msg(
            "user",
            "How much is it, and can you hold one for me until Saturday?",
        ),
        msg(
            "assistant",
            "It costs 399 rupees. I have put one aside for you.",
        ),
        msg("user", "Great, thanks! Do you also sell bookmarks?"),
    ];
    let total: usize = history.iter().map(msg_tokens).sum();
    println!("whole history: {total} tokens");
    let kept = fit_history(&history, 70, 20).unwrap();
    println!("kept {} of {} messages:", kept.len(), history.len());
    for m in &kept {
        println!("  {}: {}", m.role, m.text);
    }

    println!(
        "{}",
        truncate_to("one two three four five six seven eight nine ten", 6)
    );
    println!(
        "cost of 12k in, 800 out: {:.3} cents",
        cost_cents(12_000, 800, 300, 1_500)
    );
    println!("{:?}", split_into_chunks("a b c d e f g h", 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimates_grow_with_text() {
        assert_eq!(estimate_tokens(""), 0);
        assert!(estimate_tokens("hello world") >= 2);
        assert!(
            estimate_tokens("supercalifragilisticexpialidocious") >= 8,
            "long words count by length"
        );
        assert!(estimate_tokens("a, b, c.") >= 6, "punctuation counts");
    }

    #[test]
    fn keeps_system_and_newest() {
        let h = vec![
            msg("system", "rules"),
            msg("user", "old question here"),
            msg("user", "new one"),
        ];
        let kept = fit_history(&h, 22, 5).unwrap();
        assert_eq!(
            kept.iter().map(|m| m.text.as_str()).collect::<Vec<_>>(),
            vec!["rules", "new one"]
        );
    }

    #[test]
    fn budget_errors() {
        assert!(fit_history(&[msg("user", "x")], 10, 20).is_err());
        let long = "word ".repeat(100);
        assert!(fit_history(&[msg("system", &long)], 50, 10).is_err());
    }

    #[test]
    fn truncation_fits_and_marks() {
        let t = truncate_to(&"word ".repeat(50), 10);
        assert!(t.ends_with("[cut]"));
        assert!(estimate_tokens(&t) <= 10);
        assert_eq!(truncate_to("short", 10), "short");
    }

    #[test]
    fn cost() {
        assert!((cost_cents(1_000_000, 0, 300, 1_500) - 300.0).abs() < 1e-9);
    }

    #[test]
    fn chunks_fit_and_keep_every_word() {
        let text = "the quick brown fox jumps over the lazy dog again and again";
        let chunks = split_into_chunks(text, 4);
        assert!(chunks.iter().all(|c| estimate_tokens(c) <= 4));
        assert_eq!(chunks.join(" "), text);
    }
}
