#[derive(Debug, PartialEq)]
pub enum WorkflowState {
    Plan,
    Execute,
    Review,
    NeedsApproval,
    Done,
    Failed,
}

pub fn run_orchestrator(requires_approval: bool, approved: bool, review_ok: bool) -> WorkflowState {
    if requires_approval && !approved {
        return WorkflowState::NeedsApproval;
    }
    if review_ok {
        WorkflowState::Done
    } else {
        WorkflowState::Failed
    }
}

fn main() {
    let state = run_orchestrator(true, true, true);
    println!("Multi-Agent Orchestrator Final State: {state:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_human_approval_when_unapproved() {
        assert_eq!(
            run_orchestrator(true, false, true),
            WorkflowState::NeedsApproval
        );
    }

    #[test]
    fn completes_when_approved_and_reviewed() {
        assert_eq!(run_orchestrator(true, true, true), WorkflowState::Done);
    }
}
