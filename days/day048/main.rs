// Day 048: RefCell<T> interior mutability
// RefCell checks the borrow rules at run time, so a value can be changed through
// a shared reference. Rc<RefCell<T>> gives shared ownership plus mutation.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

pub type Inventory = Rc<RefCell<HashMap<String, u32>>>;

pub struct Shelf {
    pub label: String,
    stock: Inventory,
}

impl Shelf {
    pub fn new(label: &str, stock: &Inventory) -> Self {
        Shelf {
            label: label.to_string(),
            stock: Rc::clone(stock),
        }
    }

    pub fn restock(&self, item: &str, n: u32) {
        // &self is enough: RefCell hands out a mutable guard at run time
        *self.stock.borrow_mut().entry(item.to_string()).or_insert(0) += n;
    }

    pub fn count(&self, item: &str) -> u32 {
        self.stock.borrow().get(item).copied().unwrap_or(0)
    }

    /// Exercise: take n of an item, or fail if there aren't enough.
    pub fn take(&self, item: &str, n: u32) -> Result<(), String> {
        let mut stock = self.stock.borrow_mut();
        let have = stock.get_mut(item).ok_or(format!("no {item} at all"))?;
        if *have < n {
            return Err(format!("only {have} {item} left"));
        }
        *have -= n;
        Ok(())
    }
}

/// Counts calls without needing &mut self.
#[derive(Default)]
pub struct Counter {
    calls: Cell<u32>,
}

impl Counter {
    pub fn hit(&self) -> u32 {
        self.calls.set(self.calls.get() + 1);
        self.calls.get()
    }
}

fn main() {
    let stock: Inventory = Rc::new(RefCell::new(HashMap::new()));
    let front = Shelf::new("front", &stock);
    let back = Shelf::new("back", &stock);

    front.restock("apples", 10);
    back.restock("apples", 5);
    println!("{} sees {} apples", front.label, front.count("apples"));
    println!("take 12: {:?}", back.take("apples", 12));
    println!("take 20: {:?}", back.take("apples", 20));
    println!("{} sees {} apples", front.label, front.count("apples"));

    let reader = stock.borrow();
    println!(
        "write while reading: {:?}",
        stock.try_borrow_mut().map(|_| ())
    );
    drop(reader);
    println!(
        "write after reading: {:?}",
        stock.try_borrow_mut().map(|_| ())
    );

    let c = Counter::default();
    c.hit();
    println!("calls: {}", c.hit());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_shelves() -> (Shelf, Shelf) {
        let stock: Inventory = Rc::new(RefCell::new(HashMap::new()));
        (Shelf::new("a", &stock), Shelf::new("b", &stock))
    }

    #[test]
    fn shelves_share_stock() {
        let (a, b) = two_shelves();
        a.restock("pens", 3);
        b.restock("pens", 2);
        assert_eq!(a.count("pens"), 5);
        assert_eq!(b.count("pens"), 5);
    }

    #[test]
    fn take_is_seen_by_other_shelf() {
        let (a, b) = two_shelves();
        a.restock("cups", 4);
        assert_eq!(b.take("cups", 3), Ok(()));
        assert_eq!(a.count("cups"), 1);
        assert_eq!(b.take("cups", 2), Err("only 1 cups left".to_string()));
        assert!(b.take("plates", 1).is_err());
    }

    #[test]
    fn try_borrow_mut_fails_while_reading() {
        let cell = RefCell::new(1);
        let r = cell.borrow();
        assert!(cell.try_borrow_mut().is_err());
        drop(r);
        *cell.borrow_mut() += 1;
        assert_eq!(*cell.borrow(), 2);
    }

    #[test]
    #[should_panic(expected = "already")]
    fn double_mutable_borrow_panics() {
        let cell = RefCell::new(0);
        let _a = cell.borrow_mut();
        let _b = cell.borrow_mut();
    }

    #[test]
    fn cell_counts_through_shared_ref() {
        let c = Counter::default();
        c.hit();
        c.hit();
        assert_eq!(c.hit(), 3);
    }
}
