// Day 098: Eval harness
// A fixed set of cases with checks on the output, a score per version, and a
// list of regressions when a new version breaks what used to work.
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub enum Check {
    Contains(&'static str),
    NotContains(&'static str),
    NumberNear(f64, f64), // expected value, tolerance
    SaysUnknown,
}

pub struct Case {
    pub id: &'static str,
    pub tag: &'static str,
    pub input: &'static str,
    pub checks: Vec<Check>,
}

pub fn numbers_in(text: &str) -> Vec<f64> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .filter_map(|t| t.trim_matches('.').parse().ok())
        .collect()
}

pub fn check_passes(output: &str, check: &Check) -> bool {
    let lower = output.to_lowercase();
    match check {
        Check::Contains(s) => lower.contains(&s.to_lowercase()),
        Check::NotContains(s) => !lower.contains(&s.to_lowercase()),
        Check::NumberNear(want, tol) => numbers_in(output).iter().any(|n| (n - want).abs() <= *tol),
        Check::SaysUnknown => lower.contains("don't know") || lower.contains("not sure"),
    }
}

pub fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "return-window",
            tag: "returns",
            input: "how many days do I have to return something",
            checks: vec![Check::NumberNear(30.0, 0.0)],
        },
        Case {
            id: "earphones",
            tag: "returns",
            input: "can I return opened earphones",
            checks: vec![Check::Contains("cannot"), Check::NotContains("30 days")],
        },
        Case {
            id: "free-ship",
            tag: "delivery",
            input: "when is shipping free",
            checks: vec![Check::NumberNear(500.0, 0.0)],
        },
        Case {
            id: "express",
            tag: "delivery",
            input: "how much is express delivery",
            checks: vec![Check::NumberNear(120.0, 0.0)],
        },
        Case {
            id: "bikes",
            tag: "refusals",
            input: "do you repair bicycles",
            checks: vec![Check::SaysUnknown],
        },
        Case {
            id: "sunday",
            tag: "hours",
            input: "are you open on sunday",
            checks: vec![Check::Contains("11 am"), Check::Contains("6 pm")],
        },
    ]
}

pub fn answer_v1(q: &str) -> String {
    let q = q.to_lowercase();
    if q.contains("return") {
        "You can return items within 30 days.".into()
    } else if q.contains("free") {
        "Shipping is free over 500 rupees.".into()
    } else if q.contains("express") {
        "Express delivery costs 120 rupees.".into()
    } else if q.contains("sunday") {
        "We are open every day.".into()
    } else {
        "Please ask at the counter.".into()
    }
}

/// Fixes earphones, Sunday and unknowns, but breaks the express price.
pub fn answer_v2(q: &str) -> String {
    let q = q.to_lowercase();
    if q.contains("earphones") {
        "Opened earphones cannot be returned.".into()
    } else if q.contains("return") {
        "You can return items within 30 days.".into()
    } else if q.contains("free") {
        "Shipping is free over 500 rupees.".into()
    } else if q.contains("express") {
        "Express delivery costs 150 rupees.".into()
    } else if q.contains("sunday") {
        "On Sundays we open from 11 am to 6 pm.".into()
    } else {
        "I don't know that one; please ask at the counter.".into()
    }
}

#[derive(Debug)]
pub struct CaseResult {
    pub id: &'static str,
    pub tag: &'static str,
    pub passed: bool,
    pub output: String,
}

pub fn run_eval(answer: fn(&str) -> String, cases: &[Case]) -> Vec<CaseResult> {
    cases
        .iter()
        .map(|c| {
            let output = answer(c.input);
            let passed = c.checks.iter().all(|ch| check_passes(&output, ch));
            CaseResult {
                id: c.id,
                tag: c.tag,
                passed,
                output,
            }
        })
        .collect()
}

pub fn score(results: &[CaseResult]) -> (usize, usize) {
    (results.iter().filter(|r| r.passed).count(), results.len())
}

pub fn regressions(old: &[CaseResult], new: &[CaseResult]) -> Vec<&'static str> {
    old.iter()
        .zip(new)
        .filter(|(o, n)| o.passed && !n.passed)
        .map(|(o, _)| o.id)
        .collect()
}

/// Exercise: passed and total per tag.
pub fn by_tag(results: &[CaseResult]) -> BTreeMap<&'static str, (usize, usize)> {
    let mut m = BTreeMap::new();
    for r in results {
        let e = m.entry(r.tag).or_insert((0, 0));
        e.1 += 1;
        if r.passed {
            e.0 += 1;
        }
    }
    m
}

fn main() {
    let cases = cases();
    let v1 = run_eval(answer_v1, &cases);
    let v2 = run_eval(answer_v2, &cases);
    for (name, results) in [("v1", &v1), ("v2", &v2)] {
        let (p, t) = score(results);
        println!("{name}: {p}/{t} passed, by tag {:?}", by_tag(results));
        for r in results.iter().filter(|r| !r.passed) {
            println!("   fail {:<14} {:?}", r.id, r.output);
        }
    }
    println!("regressions in v2: {:?}", regressions(&v1, &v2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks() {
        assert!(check_passes(
            "Costs 120 rupees.",
            &Check::NumberNear(120.0, 0.0)
        ));
        assert!(check_passes("about 119.5", &Check::NumberNear(120.0, 1.0)));
        assert!(!check_passes("Costs 150.", &Check::NumberNear(120.0, 5.0)));
        assert!(check_passes("CANNOT do", &Check::Contains("cannot")));
        assert!(check_passes("I don't know", &Check::SaysUnknown));
        assert!(!check_passes(
            "within 30 days",
            &Check::NotContains("30 days")
        ));
    }

    #[test]
    fn numbers_found_in_text() {
        assert_eq!(numbers_in("from 11 am to 6 pm."), vec![11.0, 6.0]);
        assert_eq!(numbers_in("costs 2.5 or 3."), vec![2.5, 3.0]);
    }

    #[test]
    fn scores_and_regressions() {
        let c = cases();
        let (v1, v2) = (run_eval(answer_v1, &c), run_eval(answer_v2, &c));
        assert_eq!(score(&v1), (3, 6));
        assert_eq!(score(&v2), (5, 6));
        assert_eq!(
            regressions(&v1, &v2),
            vec!["express"],
            "v2 is better overall but broke one case"
        );
    }

    #[test]
    fn tag_breakdown() {
        let t = by_tag(&run_eval(answer_v2, &cases()));
        assert_eq!(t["delivery"], (1, 2));
        assert_eq!(t["returns"], (2, 2));
        assert_eq!(t.values().map(|v| v.1).sum::<usize>(), 6);
    }
}
