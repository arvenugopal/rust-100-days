# Day 093: Planner Agent

**Goal:** turn a goal into a plan of steps with dependencies, check the plan, and find an order to run it in.

## Theory
- A **planner** turns a goal ("throw a birthday party") into steps ("book the hall", "send invitations") and says which steps depend on which. In AI systems the planner is often a model; here it is rules, so the output is predictable.
- A plan is a **graph**: steps are nodes, dependencies are edges. A valid plan has unique step ids, only depends on steps that exist, and has no **cycles** (A needs B, B needs A).
- **Topological order** lists the steps so each one comes after its dependencies. Kahn's algorithm does it: start with steps that depend on nothing, run them, release the steps that were waiting only on them, repeat. If steps are left over, there's a cycle.
- Steps with no dependency between them can run at the same time. Grouping steps into **waves** shows that.
- Always **validate a model's plan** before running it, exactly as you validate tool arguments; never assume it is well-formed.
- Days 94 to 97 build the executor, reviewer, approval gate and rollback that act on a plan like this.

## Code in `main.rs`
- `Step` has an id, an action and a list of dependencies.
- `plan_for(goal)` picks a plan from a few known goals; unknown goals get an error rather than a guess.
- `order` checks duplicates and unknown dependencies, then runs Kahn's algorithm and reports any cycle.
- `main` prints the plan for a party and the order to do it in.

## Exercise
Write `waves(steps)` that groups steps into rounds: round 1 is everything with no dependencies, round 2 everything whose dependencies are all in round 1, and so on. Test it on the party plan.

## Run it
```bash
cd days/day093
rustc --edition 2021 --test main.rs -o /tmp/day093_test && /tmp/day093_test
rustc --edition 2021 main.rs -o /tmp/day093 && /tmp/day093
```
