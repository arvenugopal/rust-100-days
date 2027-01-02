// Day 009b (bonus): Memory: the Stack and the Heap
// Fixed-size values live on the stack. Growing data lives on the heap, with a
// small handle (pointer, length, capacity) on the stack. The owner frees it.

use std::cell::RefCell;
use std::mem::size_of;

/// Stack sizes in bytes. The heap part of String/Vec/Box is not counted.
pub fn stack_sizes() -> Vec<(&'static str, usize)> {
    vec![
        ("u8", size_of::<u8>()),
        ("i32", size_of::<i32>()),
        ("f64", size_of::<f64>()),
        ("[u8; 16]", size_of::<[u8; 16]>()),
        ("&str", size_of::<&str>()),
        ("String", size_of::<String>()),
        ("Vec<u64>", size_of::<Vec<u64>>()),
        ("Box<[u8; 1000]>", size_of::<Box<[u8; 1000]>>()),
    ]
}

/// Exercise: push 0..n and record the capacity each time it changes
/// (each change means a new, bigger heap block).
pub fn growth_steps(n: usize) -> Vec<usize> {
    let mut v: Vec<usize> = Vec::new();
    let mut steps = Vec::new();
    let mut last = v.capacity();
    for i in 0..n {
        v.push(i);
        if v.capacity() != last {
            last = v.capacity();
            steps.push(last);
        }
    }
    steps
}

/// Same, but with the space reserved up front: no reallocation at all.
pub fn growth_steps_reserved(n: usize) -> Vec<usize> {
    let mut v: Vec<usize> = Vec::with_capacity(n);
    let mut steps = Vec::new();
    let last = v.capacity();
    for i in 0..n {
        v.push(i);
        if v.capacity() != last {
            steps.push(v.capacity());
        }
    }
    steps
}

/// A value that writes to a shared log when it is dropped (freed).
pub struct Noisy<'a> {
    pub name: &'static str,
    pub log: &'a RefCell<Vec<String>>,
}

impl Drop for Noisy<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push(format!("drop {}", self.name));
    }
}

/// Create three values in one scope and return the order they were freed in.
pub fn drop_order() -> Vec<String> {
    let log = RefCell::new(Vec::new());
    {
        let _first = Noisy {
            name: "first",
            log: &log,
        };
        let _second = Noisy {
            name: "second",
            log: &log,
        };
        let moved = Noisy {
            name: "third",
            log: &log,
        };
        let _new_owner = moved; // a move: still freed only once
    } // end of scope: owners drop in reverse order of creation
    log.into_inner()
}

fn main() {
    for (ty, bytes) in stack_sizes() {
        println!("{ty:<16} {bytes:>3} bytes on the stack");
    }

    let short = String::from("hi");
    let long = "x".repeat(10_000);
    println!(
        "a 2-byte and a 10,000-byte String are both {} stack bytes",
        size_of::<String>()
    );
    println!(
        "their heap parts: {} and {} bytes",
        short.capacity(),
        long.capacity()
    );

    println!(
        "capacity changes pushing 100 items: {:?}",
        growth_steps(100)
    );
    println!(
        "with_capacity(100) changes: {:?}",
        growth_steps_reserved(100)
    );
    println!("drop order: {:?}", drop_order());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_are_fixed_size() {
        let sizes = stack_sizes();
        let get = |name: &str| sizes.iter().find(|(t, _)| *t == name).unwrap().1;
        assert_eq!(get("i32"), 4);
        assert_eq!(get("[u8; 16]"), 16);
        assert_eq!(get("String"), 3 * size_of::<usize>());
        assert_eq!(get("Box<[u8; 1000]>"), size_of::<usize>());
    }

    #[test]
    fn vec_grows_in_steps() {
        let steps = growth_steps(100);
        assert!(!steps.is_empty());
        assert!(steps.windows(2).all(|w| w[1] > w[0]));
        assert!(*steps.last().unwrap() >= 100);
        assert!(steps.len() < 20, "far fewer allocations than pushes");
    }

    #[test]
    fn reserved_vec_never_reallocates() {
        assert!(growth_steps_reserved(100).is_empty());
    }

    #[test]
    fn owners_drop_in_reverse_order() {
        assert_eq!(
            drop_order(),
            vec!["drop third", "drop second", "drop first"]
        );
    }
}
