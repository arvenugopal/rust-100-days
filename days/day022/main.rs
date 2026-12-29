// Day 022: if let & while let
// `if let` runs a block only when one pattern matches. `while let` keeps looping
// while it matches, which fits queues, stacks and iterators. `let else` binds or leaves.

use std::collections::VecDeque;

#[derive(Debug, PartialEq)]
pub enum Alarm {
    Critical(String),
    Minor(String),
    Cleared,
}

/// Count critical alarms with `if let`.
pub fn critical_count(alarms: &[Alarm]) -> usize {
    let mut n = 0;
    for a in alarms {
        if let Alarm::Critical(_) = a {
            n += 1;
        }
    }
    n
}

/// Drain a job stack with `while let`; returns the order jobs ran in.
pub fn run_jobs(mut stack: Vec<&str>) -> Vec<String> {
    let mut ran = Vec::new();
    while let Some(job) = stack.pop() {
        ran.push(format!("ran {job}"));
    }
    ran
}

/// `let else`: bind the value or return early.
pub fn hostname_from(line: &str) -> String {
    let Some(name) = line.strip_prefix("hostname ") else {
        return "unknown".to_string();
    };
    name.trim().to_string()
}

/// Exercise: work through a queue of hosts with `while let`. A host that fails goes to the
/// back of the queue until it has had `max_tries`. Returns (succeeded, gave_up), in order.
pub fn retry_queue(
    hosts: &[&str],
    max_tries: u32,
    succeeds_on_try: fn(&str, u32) -> bool,
) -> (Vec<String>, Vec<String>) {
    let mut queue: VecDeque<(String, u32)> = hosts.iter().map(|h| (h.to_string(), 1)).collect();
    let (mut ok, mut failed) = (Vec::new(), Vec::new());
    while let Some((host, attempt)) = queue.pop_front() {
        if succeeds_on_try(&host, attempt) {
            ok.push(host);
        } else if attempt < max_tries {
            queue.push_back((host, attempt + 1));
        } else {
            failed.push(host);
        }
    }
    (ok, failed)
}

/// Test double: "flaky" hosts succeed on their second try, "dead" ones never.
pub fn fake_ping(host: &str, attempt: u32) -> bool {
    if host.starts_with("dead") {
        false
    } else if host.starts_with("flaky") {
        attempt >= 2
    } else {
        true
    }
}

fn main() {
    let alarms = vec![
        Alarm::Critical("PSU 2 failed".into()),
        Alarm::Minor("fan speed high".into()),
        Alarm::Cleared,
        Alarm::Critical("BGP down".into()),
    ];
    println!("critical alarms: {}", critical_count(&alarms));
    if let Some(Alarm::Critical(msg)) = alarms.first() {
        println!("first alarm is critical: {msg}");
    }
    println!("{:?}", run_jobs(vec!["backup", "patch", "reboot"]));
    println!("{}", hostname_from("hostname core-sw-01"));
    println!(
        "{:?}",
        retry_queue(&["web-01", "flaky-02", "dead-03"], 3, fake_ping)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_critical() {
        let a = vec![Alarm::Critical("x".into()), Alarm::Cleared];
        assert_eq!(critical_count(&a), 1);
        assert_eq!(Alarm::Minor("y".into()), Alarm::Minor("y".into()));
    }

    #[test]
    fn stack_runs_last_in_first_out() {
        assert_eq!(run_jobs(vec!["a", "b"]), vec!["ran b", "ran a"]);
    }

    #[test]
    fn let_else() {
        assert_eq!(hostname_from("hostname edge-1"), "edge-1");
        assert_eq!(hostname_from("interface eth0"), "unknown");
    }

    #[test]
    fn retry_queue_requeues_then_gives_up() {
        let (ok, failed) = retry_queue(&["web-01", "flaky-02", "dead-03"], 3, fake_ping);
        assert_eq!(ok, vec!["web-01", "flaky-02"]);
        assert_eq!(failed, vec!["dead-03"]);
        let (ok, failed) = retry_queue(&["flaky-1"], 1, fake_ping);
        assert!(ok.is_empty());
        assert_eq!(failed, vec!["flaky-1"]);
    }
}
