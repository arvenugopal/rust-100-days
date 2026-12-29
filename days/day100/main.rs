// Day 100: Review & capstone prep
// One small help-desk assistant that uses pieces from across the course:
// redaction, retrieval with citations, tools with an approval rule, a
// hash-chained audit log, counters and a tiny eval.
use std::collections::{BTreeMap, BTreeSet};

pub const PAGES: [(&str, &str); 6] = [
    ("returns", "You can return most items within 30 days of delivery. Opened earphones cannot be returned."),
    ("shipping", "Orders over 500 rupees ship free. Express delivery costs 120 rupees and arrives the next day."),
    ("hours", "The shop is open from 10 am to 8 pm Monday to Saturday and from 11 am to 6 pm on Sunday."),
    ("gift-cards", "Gift cards are valid for one year and cannot be exchanged for cash."),
    ("membership", "Members pay 299 rupees a year and get free express delivery."),
    ("pickup", "You can pick up online orders from the shop after 4 pm the next day."), // exercise
];

const STOP: [&str; 19] = [
    "a", "an", "and", "are", "can", "do", "for", "how", "i", "is", "it", "my", "of", "on", "the",
    "to", "what", "when", "you",
];

/// Different words for the same thing, so questions meet the pages' wording.
const SAME_AS: [(&str, &str); 4] = [
    ("much", "cost"),
    ("price", "cost"),
    ("shipping", "ship"),
    ("delivered", "delivery"),
];

/// Lowercase words without stopwords, with synonyms mapped and a trailing plural "s" removed.
pub fn words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .map(|w| w.to_lowercase())
        .filter(|w| !w.is_empty() && !STOP.contains(&w.as_str()))
        .map(|w| {
            SAME_AS
                .iter()
                .find(|(from, _)| *from == w)
                .map(|(_, to)| to.to_string())
                .unwrap_or(w)
        })
        .map(|w| {
            if w.len() > 3 && w.ends_with('s') && !w.ends_with("ss") {
                w[..w.len() - 1].to_string()
            } else {
                w
            }
        })
        .collect()
}

/// Best page by word overlap, if it clears the minimum score.
pub fn retrieve(question: &str, min_score: f64) -> Option<(&'static str, &'static str, f64)> {
    let q = words(question);
    if q.is_empty() {
        return None;
    }
    PAGES
        .iter()
        .map(|(id, text)| {
            (
                *id,
                *text,
                q.intersection(&words(text)).count() as f64 / q.len() as f64,
            )
        })
        .filter(|(_, _, score)| *score >= min_score)
        .max_by(|a, b| a.2.total_cmp(&b.2).then(b.0.cmp(a.0)))
}

/// Masks email addresses and long digit runs (card or phone numbers).
pub fn redact(text: &str) -> String {
    text.split(' ')
        .map(|w| {
            let digits = w.chars().filter(|c| c.is_ascii_digit()).count();
            if w.contains('@') && w.contains('.') {
                "[EMAIL]".to_string()
            } else if digits >= 10 {
                "[NUMBER]".to_string()
            } else {
                w.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn fnv1a64(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ *b as u64).wrapping_mul(0x100000001b3)
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct RequestId(pub u32);

#[derive(Debug, PartialEq)]
pub enum Reply {
    Answer {
        text: String,
        source: Option<&'static str>,
    },
    NeedsApproval(String),
    Unknown,
}

#[derive(Default)]
pub struct Assistant {
    next_id: u32,
    pub log: Vec<String>,
    pub audit: Vec<(String, u64)>, // (entry, chained hash)
    pub counters: BTreeMap<&'static str, u32>,
}

impl Assistant {
    fn audit(&mut self, entry: String) {
        let prev = self.audit.last().map(|(_, h)| *h).unwrap_or(0);
        let hash = fnv1a64(format!("{prev:016x}|{entry}").as_bytes());
        self.audit.push((entry, hash));
    }

    pub fn verify_audit(&self) -> Result<(), usize> {
        let mut prev = 0;
        for (i, (entry, hash)) in self.audit.iter().enumerate() {
            if fnv1a64(format!("{prev:016x}|{entry}").as_bytes()) != *hash {
                return Err(i);
            }
            prev = *hash;
        }
        Ok(())
    }

    fn count(&mut self, kind: &'static str) {
        *self.counters.entry(kind).or_insert(0) += 1;
    }

    pub fn ask(&mut self, question: &str) -> Reply {
        self.next_id += 1;
        let id = RequestId(self.next_id);
        let clean = redact(question); // nothing private reaches logs or tools
        self.log.push(format!(
            "level=info request={} msg=\"question\" text=\"{clean}\"",
            id.0
        ));

        let q = clean.to_lowercase();
        let nums: Vec<f64> = q
            .split(|c: char| !c.is_ascii_digit() && c != '.')
            .filter_map(|t| t.parse().ok())
            .collect();
        let reply = if q.contains("refund") && !nums.is_empty() {
            // a risky tool: ask a person instead of acting (Day 96)
            Reply::NeedsApproval(format!(
                "refund of {} rupees needs a person to approve it",
                nums[0]
            ))
        } else if q.contains("plus") && nums.len() == 2 {
            Reply::Answer {
                text: format!("{} plus {} is {}.", nums[0], nums[1], nums[0] + nums[1]),
                source: None,
            }
        } else {
            match retrieve(&clean, 0.34) {
                Some((page, text, _)) => Reply::Answer {
                    text: format!("{text} [{page}]"),
                    source: Some(page),
                },
                None => Reply::Unknown,
            }
        };
        let kind = match &reply {
            Reply::Answer {
                source: Some(_), ..
            } => "answered_from_pages",
            Reply::Answer { .. } => "answered_by_tool",
            Reply::NeedsApproval(_) => "needs_approval",
            Reply::Unknown => "unknown",
        };
        self.count(kind);
        self.audit(format!("request {} -> {kind}", id.0));
        reply
    }
}

/// A tiny eval (Day 98): question and a phrase the reply must contain.
pub fn eval() -> (usize, usize) {
    let cases = [
        ("Can I return opened earphones?", "cannot be returned"),
        ("How much is express delivery?", "120 rupees"),
        ("When is shipping free?", "500 rupees"),
        ("Are you open on Sunday?", "11 am to 6 pm"),
        ("what is 2 plus 40", "is 42"),
        ("Do you repair bicycles?", "don't know"),
        ("When can I pick up my online order?", "after 4 pm"),
    ];
    let mut a = Assistant::default();
    let passed = cases
        .iter()
        .filter(|(q, want)| {
            let text = match a.ask(q) {
                Reply::Answer { text, .. } => text,
                Reply::Unknown => "I don't know".into(),
                other => format!("{other:?}"),
            };
            text.contains(want)
        })
        .count();
    (passed, cases.len())
}

fn main() {
    let mut a = Assistant::default();
    for q in [
        "How much is express delivery?",
        "Are you open on Sunday?",
        "what is 19 plus 23",
        "Please refund 2500 to asha@example.com, card 4111111111111111",
        "Do you repair bicycles?",
    ] {
        println!("Q: {q}\nA: {:?}\n", a.ask(q));
    }
    for line in &a.log {
        println!("log: {line}");
    }
    println!("counters: {:?}", a.counters);
    println!("audit chain ok: {:?}", a.verify_audit());
    println!("eval: {:?}", eval());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retrieval_and_citation() {
        let mut a = Assistant::default();
        let Reply::Answer { text, source } = a.ask("Is express delivery free for members?") else {
            panic!()
        };
        assert_eq!(source, Some("membership"));
        assert!(text.ends_with("[membership]"));
    }

    #[test]
    fn unknown_when_nothing_matches() {
        assert_eq!(
            Assistant::default().ask("Do you repair bicycles?"),
            Reply::Unknown
        );
    }

    #[test]
    fn tools_and_approval() {
        let mut a = Assistant::default();
        assert!(
            matches!(a.ask("what is 1.5 plus 2"), Reply::Answer { text, source: None } if text == "1.5 plus 2 is 3.5.")
        );
        assert!(matches!(
            a.ask("refund 900 please"),
            Reply::NeedsApproval(_)
        ));
    }

    #[test]
    fn private_details_never_logged() {
        let mut a = Assistant::default();
        a.ask("my email is ravi@shop.in and phone 9876543210");
        assert!(!a.log[0].contains("ravi@shop.in") && !a.log[0].contains("9876543210"));
        assert!(a.log[0].contains("[EMAIL]") && a.log[0].contains("[NUMBER]"));
    }

    #[test]
    fn audit_chain_detects_edits() {
        let mut a = Assistant::default();
        a.ask("Are you open on Sunday?");
        a.ask("what is 1 plus 1");
        assert_eq!(a.verify_audit(), Ok(()));
        a.audit[0].0 = "request 1 -> unknown".into();
        assert_eq!(a.verify_audit(), Err(0));
    }

    #[test]
    fn eval_passes_in_full() {
        let (passed, total) = eval();
        assert_eq!(passed, total);
    }
}
