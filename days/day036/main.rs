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

pub struct Temperature(pub f64);
pub struct Humidity(pub f64);

impl Metric for Temperature {
    fn value(&self) -> f64 {
        self.0
    }
}
impl Metric for Humidity {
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
    println!("{}", report_over("temperature", 38, 35));
    println!("{}", report_over("rainfall mm", 12.5, 50.0));
    let t = tally(&["red", "blue", "red"]);
    println!("red {}", t["red"]);
    println!("{}", join_debug(vec![3, 5, 8]));
    println!("{}", join_debug(["Asha", "Ravi"]));
    println!(
        "{:?} {:?}",
        peak(&[Temperature(40.0), Temperature(91.5), Temperature(70.0)]),
        peak::<Humidity>(&[])
    );
    println!("{:?}", peak(&[Humidity(62.0)]));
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
        assert_eq!(
            peak(&[Temperature(1.0), Temperature(3.0), Temperature(2.0)]),
            Some(3.0)
        );
        assert_eq!(peak::<Temperature>(&[]), None);
    }
}
