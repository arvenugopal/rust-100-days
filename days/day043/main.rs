// Day 043: Unit tests (#[test])
// Tests live next to the code in a #[cfg(test)] module. `rustc --test` (or
// `cargo test`) builds a runner that calls every #[test] function.

/// Leap year rules: divisible by 4, except centuries, except every 400 years.
pub fn is_leap_year(year: u32) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

/// A small last-in, first-out stack.
#[derive(Debug, Default)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack { items: Vec::new() }
    }

    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Exercise: remove everything.
    pub fn clear(&mut self) {
        self.items.clear();
    }
}

fn main() {
    for y in [1900, 2000, 2024, 2025] {
        println!("{y} leap year? {}", is_leap_year(y));
    }

    let mut s = Stack::new();
    s.push("first");
    s.push("second");
    println!("peek: {:?}, len: {}", s.peek(), s.len());
    println!("pop: {:?}", s.pop());
    println!("pop: {:?}", s.pop());
    println!("pop on empty: {:?}", s.pop());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_leap_years() {
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(2025));
    }

    #[test]
    fn centuries_are_not_leap_years_unless_divisible_by_400() {
        assert!(!is_leap_year(1900));
        assert!(is_leap_year(2000));
    }

    #[test]
    fn new_stack_is_empty() {
        let s: Stack<i32> = Stack::new();
        assert!(s.is_empty());
        assert_eq!(s.len(), 0);
        assert_eq!(s.peek(), None);
    }

    #[test]
    fn pop_returns_last_pushed() {
        let mut s = Stack::new();
        s.push(1);
        s.push(2);
        assert_eq!(s.pop(), Some(2));
        assert_eq!(s.pop(), Some(1));
    }

    #[test]
    fn pop_on_empty_returns_none() {
        let mut s: Stack<String> = Stack::new();
        assert_eq!(s.pop(), None);
    }

    #[test]
    fn clear_empties_the_stack() {
        let mut s = Stack::new();
        for i in 0..3 {
            s.push(i);
        }
        s.clear();
        assert!(s.is_empty());
        assert_eq!(s.pop(), None);
    }
}
