// Day 022: if let & while let
// `if let` runs a block only when one pattern matches. `while let` keeps looping
// while it matches, which fits queues, stacks and iterators. `let else` binds or leaves.

use std::collections::VecDeque;

#[derive(Debug, PartialEq)]
pub enum Notice {
    Urgent(String),
    Normal(String),
    Done,
}

/// Count urgent notices with `if let`.
pub fn urgent_count(notices: &[Notice]) -> usize {
    let mut n = 0;
    for a in notices {
        if let Notice::Urgent(_) = a {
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
pub fn name_from(line: &str) -> String {
    let Some(name) = line.strip_prefix("name: ") else {
        return "unknown".to_string();
    };
    name.trim().to_string()
}

/// Exercise: work through a queue of tasks with `while let`. A task that fails goes to the
/// back of the queue until it has had `max_tries`. Returns (succeeded, gave_up), in order.
pub fn retry_queue(
    tasks: &[&str],
    max_tries: u32,
    succeeds_on_try: fn(&str, u32) -> bool,
) -> (Vec<String>, Vec<String>) {
    let mut queue: VecDeque<(String, u32)> = tasks.iter().map(|h| (h.to_string(), 1)).collect();
    let (mut ok, mut failed) = (Vec::new(), Vec::new());
    while let Some((task, attempt)) = queue.pop_front() {
        if succeeds_on_try(&task, attempt) {
            ok.push(task);
        } else if attempt < max_tries {
            queue.push_back((task, attempt + 1));
        } else {
            failed.push(task);
        }
    }
    (ok, failed)
}

/// Test double: "flaky" tasks succeed on their second try, "broken" ones never.
pub fn fake_run(task: &str, attempt: u32) -> bool {
    if task.starts_with("broken") {
        false
    } else if task.starts_with("flaky") {
        attempt >= 2
    } else {
        true
    }
}

fn main() {
    let notices = vec![
        Notice::Urgent("pay electricity bill".into()),
        Notice::Normal("library book due Friday".into()),
        Notice::Done,
        Notice::Urgent("renew passport".into()),
    ];
    println!("urgent notices: {}", urgent_count(&notices));
    if let Some(Notice::Urgent(msg)) = notices.first() {
        println!("first notice is urgent: {msg}");
    }
    println!("{:?}", run_jobs(vec!["wash", "dry", "fold"]));
    println!("{}", name_from("name: Asha"));
    println!(
        "{:?}",
        retry_queue(&["email", "flaky-upload", "broken-print"], 3, fake_run)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_urgent() {
        let a = vec![Notice::Urgent("x".into()), Notice::Done];
        assert_eq!(urgent_count(&a), 1);
        assert_eq!(Notice::Normal("y".into()), Notice::Normal("y".into()));
    }

    #[test]
    fn stack_runs_last_in_first_out() {
        assert_eq!(run_jobs(vec!["a", "b"]), vec!["ran b", "ran a"]);
    }

    #[test]
    fn let_else() {
        assert_eq!(name_from("name: Ravi"), "Ravi");
        assert_eq!(name_from("age: 3"), "unknown");
    }

    #[test]
    fn retry_queue_requeues_then_gives_up() {
        let (ok, failed) = retry_queue(&["email", "flaky-upload", "broken-print"], 3, fake_run);
        assert_eq!(ok, vec!["email", "flaky-upload"]);
        assert_eq!(failed, vec!["broken-print"]);
        let (ok, failed) = retry_queue(&["flaky-1"], 1, fake_run);
        assert!(ok.is_empty());
        assert_eq!(failed, vec!["flaky-1"]);
    }
}
