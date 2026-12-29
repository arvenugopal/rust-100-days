// Day 033: Generics in Structs
// Structs and enums can take type parameters too: Vec<T>, Option<T> and
// Result<T, E> are all generic types. An impl block can be generic, or written
// for one concrete type only.

use std::collections::VecDeque;

/// A fixed-size ring buffer for any type: keeps the newest `capacity` items.
#[derive(Debug)]
pub struct Ring<T> {
    items: VecDeque<T>,
    capacity: usize,
}

impl<T> Ring<T> {
    pub fn new(capacity: usize) -> Self {
        Ring {
            items: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    /// Push a value; returns the one that fell off the front, if any.
    pub fn push(&mut self, value: T) -> Option<T> {
        let dropped = if self.items.len() == self.capacity {
            self.items.pop_front()
        } else {
            None
        };
        self.items.push_back(value);
        dropped
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn latest(&self) -> Option<&T> {
        self.items.back()
    }
}

/// Methods only for rings of numbers that can be summed.
impl Ring<u32> {
    /// Exercise: average of the stored values, or None when empty.
    pub fn average(&self) -> Option<f64> {
        if self.items.is_empty() {
            return None;
        }
        let sum: u64 = self.items.iter().map(|&v| u64::from(v)).sum();
        Some(sum as f64 / self.items.len() as f64)
    }
}

/// A generic pair with two different types.
#[derive(Debug, PartialEq)]
pub struct Labeled<L, V> {
    pub label: L,
    pub value: V,
}

impl<L, V> Labeled<L, V> {
    pub fn map_value<W>(self, f: impl FnOnce(V) -> W) -> Labeled<L, W> {
        Labeled {
            label: self.label,
            value: f(self.value),
        }
    }
}

fn main() {
    let mut temps: Ring<u32> = Ring::new(3);
    for v in [31, 29, 33, 30] {
        if let Some(old) = temps.push(v) {
            println!("dropped {old}");
        }
    }
    println!(
        "{temps:?} latest {:?} avg {:?}",
        temps.latest(),
        temps.average()
    );

    let mut events: Ring<String> = Ring::new(2);
    events.push("signed in".into());
    events.push("opened file".into());
    events.push("signed out".into());
    println!("events {:?}, len {}", events, events.len());

    let size = Labeled {
        label: "photo.jpg",
        value: 2_500_000_u64,
    };
    let mb = size.map_value(|b| b as f64 / 1_000_000.0);
    println!("{mb:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_drops_oldest() {
        let mut r = Ring::new(2);
        assert!(r.is_empty());
        assert_eq!(r.push(1), None);
        assert_eq!(r.push(2), None);
        assert_eq!(r.push(3), Some(1));
        assert_eq!(r.len(), 2);
        assert_eq!(r.latest(), Some(&3));
    }

    #[test]
    fn average_only_for_u32() {
        let mut r: Ring<u32> = Ring::new(4);
        assert_eq!(r.average(), None);
        r.push(10);
        r.push(20);
        assert_eq!(r.average(), Some(15.0));
    }

    #[test]
    fn labeled_map() {
        let l = Labeled {
            label: 'x',
            value: 2,
        }
        .map_value(|v| v * 10);
        assert_eq!(
            l,
            Labeled {
                label: 'x',
                value: 20
            }
        );
    }
}
