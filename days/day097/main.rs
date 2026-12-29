// Day 097: Rollback on failure
// Saga pattern: each step has an undo. When a step fails, undo the steps that
// succeeded, newest first, and record anything that couldn't be undone.
use std::cell::RefCell;
use std::rc::Rc;

pub type Run = Box<dyn Fn() -> Result<String, String>>;
pub type Undo = Box<dyn Fn(&str) -> Result<(), String>>;

pub struct SagaStep {
    pub name: &'static str,
    pub run: Run,
    pub undo: Undo,
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Completed(Vec<String>),
    RolledBack {
        failed_step: String,
        error: String,
        undone: Vec<String>,
        not_undone: Vec<String>,
    },
}

pub fn run_saga(steps: &[SagaStep]) -> Outcome {
    let mut done: Vec<(&SagaStep, String)> = Vec::new();
    for s in steps {
        match (s.run)() {
            Ok(id) => done.push((s, id)),
            Err(error) => {
                let mut undone = Vec::new();
                let mut not_undone = Vec::new();
                for (step, id) in done.iter().rev() {
                    // exercise: one retry before giving up on an undo
                    let result = (step.undo)(id).or_else(|_| (step.undo)(id));
                    match result {
                        Ok(()) => undone.push(format!("{} {id}", step.name)),
                        Err(e) => not_undone.push(format!("{} {id}: {e}", step.name)),
                    }
                }
                return Outcome::RolledBack {
                    failed_step: s.name.into(),
                    error,
                    undone,
                    not_undone,
                };
            }
        }
    }
    Outcome::Completed(done.into_iter().map(|(_, id)| id).collect())
}

/// Stands in for the hotel, train and payment services.
#[derive(Default, Debug)]
pub struct World {
    pub active: Vec<String>,
    pub log: Vec<String>,
}

pub fn trip(world: &Rc<RefCell<World>>, train_full: bool, refund_broken: bool) -> Vec<SagaStep> {
    let book = |w: &Rc<RefCell<World>>, what: &'static str, fail: bool| -> Run {
        let w = Rc::clone(w);
        Box::new(move || {
            if fail {
                return Err(format!("{what}: none available"));
            }
            let id = format!("{what}-{}", w.borrow().log.len() + 1);
            let mut w = w.borrow_mut();
            w.active.push(id.clone());
            w.log.push(format!("booked {id}"));
            Ok(id)
        })
    };
    let cancel = |w: &Rc<RefCell<World>>, fail: bool| -> Undo {
        let w = Rc::clone(w);
        Box::new(move |id| {
            if fail {
                return Err("refund service down".into());
            }
            let mut w = w.borrow_mut();
            w.active.retain(|a| a != id); // cancelling twice is harmless
            w.log.push(format!("cancelled {id}"));
            Ok(())
        })
    };
    vec![
        SagaStep {
            name: "hotel",
            run: book(world, "hotel", false),
            undo: cancel(world, false),
        },
        SagaStep {
            name: "payment",
            run: book(world, "payment", false),
            undo: cancel(world, refund_broken),
        },
        SagaStep {
            name: "train",
            run: book(world, "train", train_full),
            undo: cancel(world, false),
        },
    ]
}

fn main() {
    for (train_full, refund_broken) in [(false, false), (true, false), (true, true)] {
        let world = Rc::new(RefCell::new(World::default()));
        let outcome = run_saga(&trip(&world, train_full, refund_broken));
        println!("train full: {train_full}, refunds broken: {refund_broken}");
        println!("  {outcome:?}");
        println!("  still active: {:?}", world.borrow().active);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn all_steps_succeed() {
        let w = Rc::new(RefCell::new(World::default()));
        let Outcome::Completed(ids) = run_saga(&trip(&w, false, false)) else {
            panic!()
        };
        assert_eq!(ids.len(), 3);
        assert_eq!(w.borrow().active.len(), 3);
    }

    #[test]
    fn failure_undoes_in_reverse() {
        let w = Rc::new(RefCell::new(World::default()));
        let out = run_saga(&trip(&w, true, false));
        let Outcome::RolledBack {
            failed_step,
            undone,
            not_undone,
            ..
        } = out
        else {
            panic!()
        };
        assert_eq!(failed_step, "train");
        assert_eq!(undone, vec!["payment payment-2", "hotel hotel-1"]);
        assert!(not_undone.is_empty());
        assert!(w.borrow().active.is_empty(), "nothing left booked");
    }

    #[test]
    fn failed_undo_is_reported_and_others_still_run() {
        let w = Rc::new(RefCell::new(World::default()));
        let Outcome::RolledBack {
            undone, not_undone, ..
        } = run_saga(&trip(&w, true, true))
        else {
            panic!()
        };
        assert_eq!(not_undone, vec!["payment payment-2: refund service down"]);
        assert_eq!(undone, vec!["hotel hotel-1"]);
        assert_eq!(w.borrow().active, vec!["payment-2"]);
    }

    #[test]
    fn undo_is_retried_once() {
        let tries = Rc::new(Cell::new(0));
        let t = Rc::clone(&tries);
        let steps = vec![
            SagaStep {
                name: "a",
                run: Box::new(|| Ok("a-1".into())),
                undo: Box::new(move |_| {
                    t.set(t.get() + 1);
                    if t.get() == 1 {
                        Err("blip".into())
                    } else {
                        Ok(())
                    }
                }),
            },
            SagaStep {
                name: "b",
                run: Box::new(|| Err("no".into())),
                undo: Box::new(|_| Ok(())),
            },
        ];
        let Outcome::RolledBack {
            undone, not_undone, ..
        } = run_saga(&steps)
        else {
            panic!()
        };
        assert_eq!(
            (undone, not_undone, tries.get()),
            (vec!["a a-1".to_string()], vec![], 2)
        );
    }
}
