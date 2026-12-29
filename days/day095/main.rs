// Day 095: Reviewer agent
// Check a draft against concrete rules, send back specific issues, and loop
// writer -> reviewer a limited number of times.

#[derive(Debug, Clone)]
pub struct Facts {
    pub name: String,
    pub date: String,
    pub place: String,
    pub rsvp: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub problem: String,
    pub fix: String,
}

#[derive(Debug, PartialEq)]
pub enum Verdict {
    Approve,
    Revise(Vec<Issue>),
}

pub const MAX_WORDS: usize = 60;
const BANNED: [&str; 2] = ["asap", "mandatory"];

fn issue(problem: String, fix: String) -> Issue {
    Issue { problem, fix }
}

pub fn review(draft: &str, f: &Facts) -> Verdict {
    let mut issues = Vec::new();
    for (label, value) in [
        ("date", &f.date),
        ("place", &f.place),
        ("RSVP number", &f.rsvp),
    ] {
        if !draft.contains(value.as_str()) {
            issues.push(issue(
                format!("missing the {label}"),
                format!("add the {label}: {value}"),
            ));
        }
    }
    let words = draft.split_whitespace().count();
    if words > MAX_WORDS {
        issues.push(issue(
            format!("{words} words, limit {MAX_WORDS}"),
            "shorten it".into(),
        ));
    }
    let lower = draft.to_lowercase();
    for b in BANNED {
        if lower.contains(b) {
            issues.push(issue(format!("uses {b:?}"), format!("remove {b:?}")));
        }
    }
    // exercise: shouting
    for w in draft.split_whitespace() {
        let letters: String = w.chars().filter(|c| c.is_alphabetic()).collect();
        if letters.len() > 3 && letters.chars().all(|c| c.is_uppercase()) {
            issues.push(issue(
                format!("{letters} is in capitals"),
                "write it in normal case".into(),
            ));
        }
    }
    if issues.is_empty() {
        Verdict::Approve
    } else {
        Verdict::Revise(issues)
    }
}

fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
        if word.ends_with(['.', '!', '?']) {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// A simple writer: a first draft, then one fix per issue.
pub fn write(f: &Facts, previous: Option<&str>, issues: &[Issue]) -> String {
    let mut parts = match previous {
        None => vec![
            format!(
                "You're invited to {}'s birthday party at {}!",
                f.name, f.place
            ),
            "Please reply ASAP.".to_string(),
            "Attendance is mandatory.".to_string(),
            "It will be FANTASTIC.".to_string(),
        ],
        Some(p) => sentences(p),
    };
    for i in issues {
        if let Some(rest) = i.fix.strip_prefix("add the ") {
            let (label, value) = rest.split_once(": ").unwrap_or(("", rest));
            match label {
                "date" => parts.insert(1.min(parts.len()), format!("It starts on {value}.")),
                "place" => parts.push(format!("It is at {value}.")),
                _ => parts.push(format!("Please reply to {value}.")),
            }
        } else if let Some(word) = i.fix.strip_prefix("remove ") {
            let word = word.trim_matches('"');
            parts.retain(|p| !p.to_lowercase().contains(word)); // drop the whole sentence
        } else if i.fix == "write it in normal case" {
            let shout = i.problem.split_whitespace().next().unwrap_or("");
            let mut calm = shout.to_lowercase();
            calm[..1].make_ascii_uppercase();
            for p in parts.iter_mut() {
                *p = p.replace(shout, &calm);
            }
        }
    }
    parts.join(" ")
}

pub fn write_and_review(
    f: &Facts,
    max_rounds: usize,
) -> Result<(String, usize), (String, Vec<Issue>)> {
    let mut draft = write(f, None, &[]);
    for round in 1..=max_rounds {
        match review(&draft, f) {
            Verdict::Approve => return Ok((draft, round)),
            Verdict::Revise(issues) if round == max_rounds => return Err((draft, issues)),
            Verdict::Revise(issues) => draft = write(f, Some(&draft), &issues),
        }
    }
    unreachable!("the loop always returns")
}

fn main() {
    let facts = Facts {
        name: "Meera".into(),
        date: "Saturday 14 June, 5 pm".into(),
        place: "Lotus Hall".into(),
        rsvp: "98400 12345".into(),
    };
    let first = write(&facts, None, &[]);
    println!("first draft: {first}");
    if let Verdict::Revise(issues) = review(&first, &facts) {
        for i in &issues {
            println!("  - {} -> {}", i.problem, i.fix);
        }
    }
    match write_and_review(&facts, 3) {
        Ok((draft, rounds)) => println!("approved after {rounds} round(s): {draft}"),
        Err((draft, issues)) => println!("needs a person: {draft} {issues:?}"),
    }
    println!(
        "{:?}",
        write_and_review(&facts, 1)
            .map(|(_, r)| r)
            .map_err(|(_, i)| i.len())
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts() -> Facts {
        Facts {
            name: "Ravi".into(),
            date: "Sunday 1 June".into(),
            place: "Green Park".into(),
            rsvp: "98400 00000".into(),
        }
    }

    #[test]
    fn good_draft_is_approved() {
        let d = "Join us for Ravi's party at Green Park on Sunday 1 June. Reply to 98400 00000.";
        assert_eq!(review(d, &facts()), Verdict::Approve);
    }

    #[test]
    fn missing_facts_and_banned_words() {
        let Verdict::Revise(issues) = review("Party at Green Park, reply asap", &facts()) else {
            panic!()
        };
        let problems: Vec<&str> = issues.iter().map(|i| i.problem.as_str()).collect();
        assert_eq!(
            problems,
            vec![
                "missing the date",
                "missing the RSVP number",
                "uses \"asap\""
            ]
        );
    }

    #[test]
    fn length_limit() {
        let long = format!(
            "Green Park Sunday 1 June 98400 00000 {}",
            "word ".repeat(70)
        );
        assert!(
            matches!(review(&long, &facts()), Verdict::Revise(i) if i[0].problem.contains("limit"))
        );
    }

    #[test]
    fn loop_converges_or_hands_over() {
        let (draft, rounds) = write_and_review(&facts(), 3).unwrap();
        assert_eq!(review(&draft, &facts()), Verdict::Approve);
        assert_eq!(rounds, 2);
        assert!(write_and_review(&facts(), 1).is_err());
    }

    #[test]
    fn shouting_is_flagged_and_fixed() {
        let Verdict::Revise(issues) = review(
            "GREAT party at Green Park Sunday 1 June 98400 00000 OK",
            &facts(),
        ) else {
            panic!()
        };
        assert_eq!(
            issues,
            vec![Issue {
                problem: "GREAT is in capitals".into(),
                fix: "write it in normal case".into()
            }]
        );
        assert!(write(&facts(), Some("GREAT party"), &issues).starts_with("Great party"));
    }
}
