# Day 096: Human Approval Gate

**Goal:** hold risky actions until a person approves them, with clear reasons, a second person for large amounts, and an expiry time.

## Theory
- Some actions shouldn't run on an agent's word alone: refunds above a limit, deleting records, emailing customers, anything that spends money or can't be undone. A **human approval gate** puts them in a queue until a person says yes.
- A **policy** decides what needs approval, and says **why** ("refund of 2500 is above the 2000 limit"). The approver needs the reason and the exact action to decide well.
- The request must be **exact and frozen**: approving "refund 2500 to order 77" must not let the agent then refund 25000. Store the action itself in the request, and run only that.
- **Separation of duties**: the person (or agent) that asked can't approve its own request. For larger amounts, require two different approvers.
- Requests **expire**. An approval given days later, when things have changed, shouldn't still be valid.
- Record every decision (who, when, what) in the audit log (Day 80).
- In this app, the same idea is why sending, paying and deleting wait for your yes.

## Code in `main.rs`
- `Action` is what the agent wants to do; `needs_approval` applies the policy and returns the reason.
- `Gate::submit` runs safe actions at once and queues risky ones as `Pending` requests with an id and a deadline.
- `approve` and `reject` check the approver, the expiry and (exercise) the second approval for big refunds. `run_approved` executes only approved requests, once.
- Time is passed in as seconds, so tests control it.

## Exercise
Require **two different approvers** for refunds above 10,000 rupees: the first approval leaves the request pending with one approval recorded, and only the second makes it runnable. Test that the same person can't approve twice.

## Run it
```bash
cd days/day096
rustc --edition 2021 --test main.rs -o /tmp/day096_test && /tmp/day096_test
rustc --edition 2021 main.rs -o /tmp/day096 && /tmp/day096
```
