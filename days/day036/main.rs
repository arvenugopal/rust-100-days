// Day 036: Trait Bounds & where
// A bound says what a generic type must be able to do: `T: Display + PartialOrd`.
// When bounds get long, move them into a `where` clause. `impl Trait` in a
// parameter is shorthand for a generic with that bound.

use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::hash::Hash;

/// Needs Display to print and PartialOrd to compare.
pub fn report_over<T: Display + PartialOrd>(name: &str, value: T, limit: T) -> String {
    if value > limit {
        format!("ALERT {name}: {value} over {limit}")
    } else {
        format!("ok {name}: {value}")
    }
}

/// Count occurrences of any hashable, cloneable item.
pub fn tally<T>(items: &[T]) -> HashMap<T, usize>
where
    T: Eq + Hash + Clone,
{
    let mut m = HashMap::new();
    for i in items {
        *m.entry(i.clone()).or_insert(0) += 1;
    }
    m
}

/// `impl Trait` argument: any iterator of things we can Debug-print.
pub fn join_debug(items: impl IntoIterator<Item = impl Debug>) -> String {
    items
        .into_iter()
        .map(|i| format!("{i:?}"))
        .collect::<Vec<_>>()
        .join(", ")
}

pub trait Metric {
    fn value(&self) -> f64;
}

pub struct Cpu(pub f64);
pub struct Mem(pub f64);

impl Metric for Cpu {
    fn value(&self) -> f64 {
        self.0
    }
}
impl Metric for Mem {
    fn value(&self) -> f64 {
        self.0
    }
}

/// Exercise: the highest metric value from a list of any one Metric type, with a where clause.
pub fn peak<M>(metrics: &[M]) -> Option<f64>
where
    M: Metric,
{
    metrics.iter().map(Metric::value).reduce(f64::max)
}

fn main() {
    println!("{}", report_over("cpu %", 92, 80));
    println!("{}", report_over("rtt ms", 12.5, 50.0));
    let t = tally(&["ERROR", "WARN", "ERROR"]);
    println!("errors {}", t["ERROR"]);
    println!("{}", join_debug(vec![22, 443]));
    println!("{}", join_debug(["eth0", "eth1"]));
    println!(
        "{:?} {:?}",
        peak(&[Cpu(40.0), Cpu(91.5), Cpu(70.0)]),
        peak::<Mem>(&[])
    );
    println!("{:?}", peak(&[Mem(62.0)]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports() {
        assert_eq!(report_over("x", 5, 3), "ALERT x: 5 over 3");
        assert_eq!(report_over("y", "a", "b"), "ok y: a");
    }

    #[test]
    fn tallies() {
        let t = tally(&[1, 2, 1, 1]);
        assert_eq!(t[&1], 3);
        assert_eq!(t[&2], 1);
    }

    #[test]
    fn debug_join_and_peak() {
        assert_eq!(join_debug(vec!["a", "b"]), "\"a\", \"b\"");
        assert_eq!(peak(&[Cpu(1.0), Cpu(3.0), Cpu(2.0)]), Some(3.0));
        assert_eq!(peak::<Cpu>(&[]), None);
    }
}
