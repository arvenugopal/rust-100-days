// Day 096: Human approval gate
// Risky actions wait in a queue for a person. Requests are exact, expire, can't
// be approved by the requester, and big refunds need two approvers.
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Refund { order: u32, rupees: u32 },
    DeleteCustomer { id: u32 },
    SendReceipt { order: u32 },
}

pub const REFUND_LIMIT: u32 = 2_000;
pub const TWO_PERSON_LIMIT: u32 = 10_000;
pub const EXPIRES_AFTER_SECS: u64 = 3_600;

pub fn needs_approval(a: &Action) -> Option<String> {
    match a {
        Action::Refund { rupees, .. } if *rupees > REFUND_LIMIT => Some(format!(
            "refund of {rupees} is above the {REFUND_LIMIT} limit"
        )),
        Action::DeleteCustomer { id } => Some(format!("deleting customer {id} can't be undone")),
        _ => None,
    }
}

fn approvals_needed(a: &Action) -> usize {
    match a {
        Action::Refund { rupees, .. } if *rupees > TWO_PERSON_LIMIT => 2,
        _ => 1,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Pending,
    Approved,
    Rejected(String),
    Done,
}

#[derive(Debug, Clone)]
pub struct Request {
    pub id: u32,
    pub action: Action,
    pub reason: String,
    pub requested_by: String,
    pub created: u64,
    pub approvals: Vec<String>,
    pub state: State,
}

#[derive(Default)]
pub struct Gate {
    pub requests: BTreeMap<u32, Request>,
    pub log: Vec<String>,
    pub executed: Vec<Action>,
}

impl Gate {
    pub fn submit(&mut self, action: Action, by: &str, now: u64) -> Result<String, u32> {
        match needs_approval(&action) {
            None => {
                self.log.push(format!(
                    "{now} ran {action:?} for {by} (no approval needed)"
                ));
                self.executed.push(action);
                Ok("done".into())
            }
            Some(reason) => {
                let id = self.requests.len() as u32 + 1;
                self.log
                    .push(format!("{now} {by} asked for {action:?}: {reason}"));
                self.requests.insert(
                    id,
                    Request {
                        id,
                        action,
                        reason,
                        requested_by: by.into(),
                        created: now,
                        approvals: vec![],
                        state: State::Pending,
                    },
                );
                Err(id) // queued; the caller gets the request id
            }
        }
    }

    pub fn approve(&mut self, id: u32, approver: &str, now: u64) -> Result<State, String> {
        let r = self
            .requests
            .get_mut(&id)
            .ok_or(format!("no request {id}"))?;
        if r.state != State::Pending {
            return Err(format!("request {id} is {:?}, not pending", r.state));
        }
        if now > r.created + EXPIRES_AFTER_SECS {
            r.state = State::Rejected("expired".into());
            return Err(format!("request {id} has expired"));
        }
        if approver == r.requested_by {
            return Err("you can't approve your own request".into());
        }
        if r.approvals.iter().any(|a| a == approver) {
            return Err(format!("{approver} has already approved request {id}"));
        }
        r.approvals.push(approver.into());
        if r.approvals.len() >= approvals_needed(&r.action) {
            r.state = State::Approved;
        }
        self.log.push(format!(
            "{now} {approver} approved request {id} ({}/{})",
            r.approvals.len(),
            approvals_needed(&r.action)
        ));
        Ok(r.state.clone())
    }

    pub fn reject(&mut self, id: u32, by: &str, why: &str, now: u64) -> Result<(), String> {
        let r = self
            .requests
            .get_mut(&id)
            .ok_or(format!("no request {id}"))?;
        if r.state != State::Pending {
            return Err(format!("request {id} is not pending"));
        }
        r.state = State::Rejected(why.into());
        self.log
            .push(format!("{now} {by} rejected request {id}: {why}"));
        Ok(())
    }

    /// Runs each approved request exactly once.
    pub fn run_approved(&mut self, now: u64) -> Vec<u32> {
        let mut ran = Vec::new();
        for r in self
            .requests
            .values_mut()
            .filter(|r| r.state == State::Approved)
        {
            self.executed.push(r.action.clone());
            r.state = State::Done;
            self.log
                .push(format!("{now} ran request {}: {:?}", r.id, r.action));
            ran.push(r.id);
        }
        ran
    }
}

fn main() {
    let mut gate = Gate::default();
    println!(
        "{:?}",
        gate.submit(Action::SendReceipt { order: 77 }, "agent", 0)
    );
    println!(
        "{:?}",
        gate.submit(
            Action::Refund {
                order: 77,
                rupees: 500
            },
            "agent",
            1
        )
    );
    let big = gate
        .submit(
            Action::Refund {
                order: 78,
                rupees: 2_500,
            },
            "agent",
            2,
        )
        .unwrap_err();
    let huge = gate
        .submit(
            Action::Refund {
                order: 79,
                rupees: 15_000,
            },
            "agent",
            3,
        )
        .unwrap_err();
    let delete = gate
        .submit(Action::DeleteCustomer { id: 9 }, "agent", 4)
        .unwrap_err();

    println!("{:?}", gate.approve(big, "agent", 10));
    println!("{:?}", gate.approve(big, "asha", 10));
    println!("{:?}", gate.approve(huge, "asha", 11));
    println!("{:?}", gate.approve(huge, "asha", 12));
    println!("{:?}", gate.approve(huge, "ravi", 13));
    println!(
        "{:?}",
        gate.reject(delete, "asha", "customer has open orders", 14)
    );
    println!("ran: {:?}", gate.run_approved(20));
    println!("ran again: {:?}", gate.run_approved(21));
    for line in &gate.log {
        println!("  {line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy() {
        assert!(needs_approval(&Action::Refund {
            order: 1,
            rupees: 2_000
        })
        .is_none());
        assert_eq!(
            needs_approval(&Action::Refund {
                order: 1,
                rupees: 2_001
            })
            .unwrap(),
            "refund of 2001 is above the 2000 limit"
        );
        assert!(needs_approval(&Action::DeleteCustomer { id: 1 }).is_some());
    }

    #[test]
    fn nothing_risky_runs_without_approval() {
        let mut g = Gate::default();
        let id = g
            .submit(Action::DeleteCustomer { id: 3 }, "agent", 0)
            .unwrap_err();
        assert!(g.run_approved(1).is_empty());
        assert!(g.executed.is_empty());
        g.approve(id, "asha", 5).unwrap();
        assert_eq!(g.run_approved(6), vec![id]);
        assert_eq!(g.run_approved(7), Vec::<u32>::new(), "runs once");
    }

    #[test]
    fn requester_cannot_approve_and_expiry_applies() {
        let mut g = Gate::default();
        let id = g
            .submit(
                Action::Refund {
                    order: 2,
                    rupees: 3_000,
                },
                "ravi",
                0,
            )
            .unwrap_err();
        assert!(g.approve(id, "ravi", 1).is_err());
        assert_eq!(
            g.approve(id, "asha", EXPIRES_AFTER_SECS + 1),
            Err(format!("request {id} has expired"))
        );
        assert_eq!(g.requests[&id].state, State::Rejected("expired".into()));
    }

    #[test]
    fn rejected_never_runs() {
        let mut g = Gate::default();
        let id = g
            .submit(Action::DeleteCustomer { id: 1 }, "agent", 0)
            .unwrap_err();
        g.reject(id, "asha", "no", 1).unwrap();
        assert!(g.approve(id, "ravi", 2).is_err());
        assert!(g.run_approved(3).is_empty());
    }

    #[test]
    fn big_refunds_need_two_people() {
        let mut g = Gate::default();
        let id = g
            .submit(
                Action::Refund {
                    order: 5,
                    rupees: 12_000,
                },
                "agent",
                0,
            )
            .unwrap_err();
        assert_eq!(g.approve(id, "asha", 1), Ok(State::Pending));
        assert!(g.approve(id, "asha", 2).is_err());
        assert_eq!(g.approve(id, "ravi", 3), Ok(State::Approved));
        assert_eq!(g.run_approved(4), vec![id]);
    }
}
