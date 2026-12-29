// Day 094: Executor agent
// Run a checked plan in dependency order. Results flow to later steps; a
// failure skips only the steps that depended on it.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub id: String,
    pub action: String,
    pub deps: Vec<String>,
}

pub fn step(id: &str, action: &str, deps: &[&str]) -> Step {
    Step {
        id: id.into(),
        action: action.into(),
        deps: deps.iter().map(|d| d.to_string()).collect(),
    }
}

/// Checks ids and dependencies, then returns the steps in an order where each
/// step comes after everything it depends on (Kahn's algorithm).
pub fn order(steps: &[Step]) -> Result<Vec<String>, String> {
    let mut seen = BTreeSet::new();
    for s in steps {
        if !seen.insert(s.id.as_str()) {
            return Err(format!("duplicate step id {}", s.id));
        }
    }
    for s in steps {
        if let Some(d) = s.deps.iter().find(|d| !seen.contains(d.as_str())) {
            return Err(format!("step {} depends on unknown step {d}", s.id));
        }
    }
    let mut waiting: BTreeMap<&str, usize> = steps
        .iter()
        .map(|s| (s.id.as_str(), s.deps.len()))
        .collect();
    let mut ready: Vec<&str> = steps
        .iter()
        .filter(|s| s.deps.is_empty())
        .map(|s| s.id.as_str())
        .collect();
    let mut out = Vec::new();
    while let Some(id) = ready.first().copied() {
        ready.remove(0);
        out.push(id.to_string());
        for s in steps.iter().filter(|s| s.deps.iter().any(|d| d == id)) {
            let n = waiting.get_mut(s.id.as_str()).unwrap();
            *n -= 1;
            if *n == 0 {
                ready.push(s.id.as_str());
            }
        }
    }
    if out.len() < steps.len() {
        let stuck: Vec<&str> = steps
            .iter()
            .map(|s| s.id.as_str())
            .filter(|id| !out.iter().any(|o| o == id))
            .collect();
        return Err(format!("dependency cycle among: {}", stuck.join(", ")));
    }
    Ok(out)
}

pub type Context = BTreeMap<String, String>;
pub type Handler = Box<dyn Fn(&Context) -> Result<String, String>>;

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Done(String),
    Failed(String),
    Skipped(String),
}

#[derive(Debug, Default)]
pub struct Report {
    pub statuses: BTreeMap<String, Status>,
    pub attempts: BTreeMap<String, u32>,
    pub order: Vec<String>,
}

pub fn execute(
    steps: &[Step],
    handlers: &BTreeMap<&str, Handler>,
    retries: u32,
) -> Result<Report, String> {
    let run_order = order(steps)?;
    let mut ctx = Context::new();
    let mut report = Report {
        order: run_order.clone(),
        ..Default::default()
    };
    for id in run_order {
        let s = steps.iter().find(|s| s.id == id).unwrap();
        if let Some(bad) = s.deps.iter().find(|d| !ctx.contains_key(*d)) {
            report.statuses.insert(
                id,
                Status::Skipped(format!("needs {bad}, which did not finish")),
            );
            continue;
        }
        let Some(handler) = handlers.get(s.action.as_str()) else {
            report
                .statuses
                .insert(id, Status::Failed(format!("no handler for {:?}", s.action)));
            continue;
        };
        let mut attempt = 0;
        let result = loop {
            attempt += 1;
            match handler(&ctx) {
                Err(_) if attempt <= retries => continue, // exercise: try again
                other => break other,
            }
        };
        report.attempts.insert(id.clone(), attempt);
        match result {
            Ok(out) => {
                ctx.insert(id.clone(), out.clone());
                report.statuses.insert(id, Status::Done(out));
            }
            Err(e) => {
                report.statuses.insert(id, Status::Failed(e));
            }
        }
    }
    Ok(report)
}

pub fn party_plan() -> Vec<Step> {
    vec![
        step("guests", "make guest list", &[]),
        step("hall", "book hall", &["guests"]),
        step("cake", "order cake", &["guests"]),
        step("invite", "send invitations", &["hall"]),
        step("candles", "buy candles", &["cake"]),
    ]
}

pub fn party_handlers(cake_shop_open: bool) -> BTreeMap<&'static str, Handler> {
    let mut h: BTreeMap<&str, Handler> = BTreeMap::new();
    h.insert("make guest list", Box::new(|_| Ok("24 guests".into())));
    h.insert(
        "book hall",
        Box::new(|c| Ok(format!("Lotus Hall for {}", c["guests"]))),
    );
    h.insert(
        "order cake",
        Box::new(move |c| {
            if cake_shop_open {
                Ok(format!("2 kg cake for {}", c["guests"]))
            } else {
                Err("cake shop closed".into())
            }
        }),
    );
    h.insert(
        "send invitations",
        Box::new(|c| Ok(format!("invitations sent for {}", c["hall"]))),
    );
    h.insert("buy candles", Box::new(|_| Ok("10 candles".into())));
    h
}

fn main() {
    for open in [true, false] {
        println!("cake shop open: {open}");
        let report = execute(&party_plan(), &party_handlers(open), 0).unwrap();
        for id in &report.order {
            println!("  {id:<8} {:?}", report.statuses[id]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn everything_runs_and_results_flow() {
        let r = execute(&party_plan(), &party_handlers(true), 0).unwrap();
        assert!(r.statuses.values().all(|s| matches!(s, Status::Done(_))));
        assert_eq!(
            r.statuses["invite"],
            Status::Done("invitations sent for Lotus Hall for 24 guests".into())
        );
    }

    #[test]
    fn failure_skips_only_dependents() {
        let r = execute(&party_plan(), &party_handlers(false), 0).unwrap();
        assert_eq!(
            r.statuses["cake"],
            Status::Failed("cake shop closed".into())
        );
        assert!(matches!(r.statuses["candles"], Status::Skipped(_)));
        assert!(matches!(r.statuses["invite"], Status::Done(_)));
    }

    #[test]
    fn unknown_action_fails_that_step() {
        let plan = vec![
            step("a", "fly to the moon", &[]),
            step("b", "make guest list", &[]),
        ];
        let r = execute(&plan, &party_handlers(true), 0).unwrap();
        assert!(matches!(r.statuses["a"], Status::Failed(_)));
        assert!(matches!(r.statuses["b"], Status::Done(_)));
    }

    #[test]
    fn bad_plan_is_rejected_before_running() {
        assert!(execute(&[step("a", "x", &["a"])], &party_handlers(true), 0).is_err());
    }

    #[test]
    fn retries_count_attempts() {
        let calls = Rc::new(Cell::new(0));
        let c = calls.clone();
        let mut h: BTreeMap<&str, Handler> = BTreeMap::new();
        h.insert(
            "flaky",
            Box::new(move |_| {
                c.set(c.get() + 1);
                if c.get() < 2 {
                    Err("busy".into())
                } else {
                    Ok("ok".into())
                }
            }),
        );
        let plan = vec![step("x", "flaky", &[])];
        let r = execute(&plan, &h, 2).unwrap();
        assert_eq!(r.statuses["x"], Status::Done("ok".into()));
        assert_eq!(r.attempts["x"], 2);
        calls.set(0);
        let r = execute(&plan, &h, 0).unwrap();
        assert!(matches!(r.statuses["x"], Status::Failed(_)));
    }
}
