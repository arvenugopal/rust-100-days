// Day 093: Planner agent
// A plan is a graph of steps and dependencies. Check it (unique ids, known
// dependencies, no cycles) and find an order to run it in.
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

pub fn plan_for(goal: &str) -> Result<Vec<Step>, String> {
    let g = goal.to_lowercase();
    if g.contains("party") {
        Ok(vec![
            step("guests", "make the guest list", &[]),
            step("budget", "set a budget", &[]),
            step("hall", "book the hall", &["budget", "guests"]),
            step("cake", "order the cake", &["budget", "guests"]),
            step("invite", "send invitations", &["hall"]),
            step("remind", "remind guests the day before", &["invite"]),
        ])
    } else if g.contains("move") {
        Ok(vec![
            step("date", "fix the moving date", &[]),
            step("movers", "book the movers", &["date"]),
            step("pack", "pack the boxes", &["date"]),
            step("address", "update the address with the bank", &["date"]),
            step("move", "move on the day", &["movers", "pack"]),
        ])
    } else {
        Err(format!("no plan template for {goal:?}"))
    }
}

/// Exercise: steps grouped into rounds that can run together.
pub fn waves(steps: &[Step]) -> Result<Vec<Vec<String>>, String> {
    order(steps)?; // reject bad plans first
    let mut done: BTreeSet<String> = BTreeSet::new();
    let mut out = Vec::new();
    while done.len() < steps.len() {
        let wave: Vec<String> = steps
            .iter()
            .filter(|s| !done.contains(&s.id) && s.deps.iter().all(|d| done.contains(d)))
            .map(|s| s.id.clone())
            .collect();
        done.extend(wave.iter().cloned());
        out.push(wave);
    }
    Ok(out)
}

fn main() {
    let plan = plan_for("Throw a birthday party for Meera").unwrap();
    for s in &plan {
        println!("{:<7} {:<30} needs {:?}", s.id, s.action, s.deps);
    }
    println!("order: {:?}", order(&plan).unwrap());
    println!("waves: {:?}", waves(&plan).unwrap());
    println!("{:?}", plan_for("learn the violin"));

    let broken = vec![
        step("a", "first", &["c"]),
        step("b", "second", &["a"]),
        step("c", "third", &["b"]),
    ];
    println!("{:?}", order(&broken));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pos(order: &[String], id: &str) -> usize {
        order.iter().position(|o| o == id).unwrap()
    }

    #[test]
    fn dependencies_come_first() {
        for goal in ["party", "move house"] {
            let plan = plan_for(goal).unwrap();
            let o = order(&plan).unwrap();
            assert_eq!(o.len(), plan.len());
            for s in &plan {
                for d in &s.deps {
                    assert!(pos(&o, d) < pos(&o, &s.id), "{d} before {}", s.id);
                }
            }
        }
    }

    #[test]
    fn bad_plans_are_rejected() {
        assert_eq!(
            order(&[step("a", "x", &[]), step("a", "y", &[])]),
            Err("duplicate step id a".into())
        );
        assert_eq!(
            order(&[step("a", "x", &["zzz"])]),
            Err("step a depends on unknown step zzz".into())
        );
        let cycle = order(&[
            step("a", "x", &["b"]),
            step("b", "y", &["a"]),
            step("c", "z", &[]),
        ]);
        assert_eq!(cycle, Err("dependency cycle among: a, b".into()));
    }

    #[test]
    fn unknown_goal_is_an_error() {
        assert!(plan_for("build a rocket").is_err());
    }

    #[test]
    fn waves_group_parallel_steps() {
        let w = waves(&plan_for("party").unwrap()).unwrap();
        assert_eq!(
            w,
            vec![
                vec!["guests", "budget"],
                vec!["hall", "cake"],
                vec!["invite"],
                vec!["remind"]
            ]
        );
        assert!(waves(&[step("a", "x", &["a"])]).is_err());
    }
}
