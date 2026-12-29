// Day 070: Retry with backoff
// Retry only temporary errors, wait longer each time (with a cap and jitter),
// and stop after a number of attempts or a total time budget.
use std::cell::{Cell, RefCell};

#[derive(Debug, Clone, PartialEq)]
pub enum CallError {
    Temporary {
        reason: String,
        retry_after_ms: Option<u64>,
    },
    Permanent(String),
}

#[derive(Debug, PartialEq)]
pub enum RetryError {
    Failed { attempts: u32, last: CallError },
    GaveUp { attempts: u32, waited_ms: u64 },
}

#[derive(Debug, Clone, Copy)]
pub struct Policy {
    pub max_attempts: u32,
    pub base_ms: u64,
    pub cap_ms: u64,
    pub budget_ms: u64,
    pub jitter: bool,
}

/// Exponential backoff for the n-th retry (1-based), capped.
pub fn backoff_ms(p: &Policy, retry: u32) -> u64 {
    let factor = 1u64
        .checked_shl(retry.saturating_sub(1))
        .unwrap_or(u64::MAX);
    p.base_ms.saturating_mul(factor).min(p.cap_ms)
}

/// Tiny xorshift random numbers: deterministic for a given seed.
pub struct Rng(Cell<u64>);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(Cell::new(seed.max(1)))
    }
    pub fn below(&self, n: u64) -> u64 {
        let mut x = self.0.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0.set(x);
        if n == 0 {
            0
        } else {
            x % (n + 1)
        }
    }
}

pub fn retry<T>(
    policy: Policy,
    rng: &Rng,
    mut op: impl FnMut(u32) -> Result<T, CallError>,
    mut sleep: impl FnMut(u64),
) -> Result<T, RetryError> {
    let mut waited = 0;
    let mut attempt = 0;
    loop {
        attempt += 1;
        let err = match op(attempt) {
            Ok(v) => return Ok(v),
            Err(e @ CallError::Permanent(_)) => {
                return Err(RetryError::Failed {
                    attempts: attempt,
                    last: e,
                })
            }
            Err(e) => e,
        };
        if attempt >= policy.max_attempts {
            return Err(RetryError::Failed {
                attempts: attempt,
                last: err,
            });
        }
        let delay = match &err {
            // exercise: the server told us how long to wait
            CallError::Temporary {
                retry_after_ms: Some(ms),
                ..
            } => (*ms).min(policy.cap_ms),
            _ => {
                let b = backoff_ms(&policy, attempt);
                if policy.jitter {
                    rng.below(b)
                } else {
                    b
                }
            }
        };
        if waited + delay > policy.budget_ms {
            return Err(RetryError::GaveUp {
                attempts: attempt,
                waited_ms: waited,
            });
        }
        sleep(delay);
        waited += delay;
    }
}

fn temporary(reason: &str) -> CallError {
    CallError::Temporary {
        reason: reason.into(),
        retry_after_ms: None,
    }
}

fn main() {
    let policy = Policy {
        max_attempts: 5,
        base_ms: 100,
        cap_ms: 2_000,
        budget_ms: 10_000,
        jitter: false,
    };
    println!(
        "backoff: {:?}",
        (1..=6).map(|n| backoff_ms(&policy, n)).collect::<Vec<_>>()
    );

    let waits = RefCell::new(Vec::new());
    let flaky = |attempt: u32| {
        if attempt < 3 {
            Err(temporary("503 busy"))
        } else {
            Ok("order list")
        }
    };
    let result = retry(policy, &Rng::new(7), flaky, |ms| {
        waits.borrow_mut().push(ms)
    });
    println!("{result:?} after waiting {:?}", waits.borrow());

    let rng = Rng::new(42);
    let jittered = Policy {
        jitter: true,
        ..policy
    };
    let waits = RefCell::new(Vec::new());
    let _ = retry(
        jittered,
        &rng,
        |_| Err::<(), _>(temporary("timeout")),
        |ms| waits.borrow_mut().push(ms),
    );
    println!("with jitter the waits were {:?}", waits.borrow());

    println!(
        "{:?}",
        retry(
            policy,
            &Rng::new(1),
            |_| Err::<(), _>(CallError::Permanent("404".into())),
            |_| {}
        )
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> Policy {
        Policy {
            max_attempts: 4,
            base_ms: 100,
            cap_ms: 1_000,
            budget_ms: 60_000,
            jitter: false,
        }
    }

    #[test]
    fn backoff_doubles_and_caps() {
        let p = policy();
        assert_eq!(
            (1..=6).map(|n| backoff_ms(&p, n)).collect::<Vec<_>>(),
            vec![100, 200, 400, 800, 1000, 1000]
        );
        assert_eq!(
            backoff_ms(&p, 200),
            1000,
            "no overflow on huge attempt numbers"
        );
    }

    #[test]
    fn succeeds_after_temporary_errors() {
        let mut waits = Vec::new();
        let r = retry(
            policy(),
            &Rng::new(1),
            |a| if a < 3 { Err(temporary("x")) } else { Ok(a) },
            |ms| waits.push(ms),
        );
        assert_eq!(r, Ok(3));
        assert_eq!(waits, vec![100, 200]);
    }

    #[test]
    fn permanent_error_is_not_retried() {
        let calls = Cell::new(0);
        let r = retry(
            policy(),
            &Rng::new(1),
            |_| {
                calls.set(calls.get() + 1);
                Err::<(), _>(CallError::Permanent("400".into()))
            },
            |_| {},
        );
        assert!(matches!(r, Err(RetryError::Failed { attempts: 1, .. })));
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn stops_at_max_attempts_and_budget() {
        let r = retry(
            policy(),
            &Rng::new(1),
            |_| Err::<(), _>(temporary("x")),
            |_| {},
        );
        assert!(matches!(r, Err(RetryError::Failed { attempts: 4, .. })));
        let tight = Policy {
            budget_ms: 250,
            max_attempts: 10,
            ..policy()
        };
        let r = retry(
            tight,
            &Rng::new(1),
            |_| Err::<(), _>(temporary("x")),
            |_| {},
        );
        assert_eq!(
            r,
            Err(RetryError::GaveUp {
                attempts: 2,
                waited_ms: 100
            })
        );
    }

    #[test]
    fn jitter_stays_within_backoff_and_repeats_for_a_seed() {
        let p = Policy {
            jitter: true,
            max_attempts: 6,
            ..policy()
        };
        let run = |seed| {
            let mut w = Vec::new();
            let _ = retry(
                p,
                &Rng::new(seed),
                |_| Err::<(), _>(temporary("x")),
                |ms| w.push(ms),
            );
            w
        };
        let a = run(9);
        assert_eq!(a, run(9));
        for (i, ms) in a.iter().enumerate() {
            assert!(*ms <= backoff_ms(&p, i as u32 + 1));
        }
    }

    #[test]
    fn retry_after_is_respected() {
        let mut waits = Vec::new();
        let r = retry(
            policy(),
            &Rng::new(1),
            |a| match a {
                1 => Err(CallError::Temporary {
                    reason: "429".into(),
                    retry_after_ms: Some(700),
                }),
                2 => Err(CallError::Temporary {
                    reason: "429".into(),
                    retry_after_ms: Some(5_000),
                }),
                _ => Ok("ok"),
            },
            |ms| waits.push(ms),
        );
        assert_eq!(r, Ok("ok"));
        assert_eq!(waits, vec![700, 1000], "second wait is capped");
    }
}
