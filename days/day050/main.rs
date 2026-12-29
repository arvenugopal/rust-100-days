// Day 050: Mutex<T> & locks
// A Mutex lets one thread at a time change a value. Arc<Mutex<T>> shares it
// between threads; the lock is released when the guard goes out of scope.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

#[derive(Clone, Default)]
pub struct Bank {
    balances: Arc<Mutex<HashMap<String, i64>>>,
}

impl Bank {
    pub fn deposit(&self, name: &str, amount: i64) {
        let mut b = self.balances.lock().unwrap();
        *b.entry(name.to_string()).or_insert(0) += amount;
    } // guard dropped here, lock released

    pub fn balance(&self, name: &str) -> i64 {
        self.balances
            .lock()
            .unwrap()
            .get(name)
            .copied()
            .unwrap_or(0)
    }

    /// Both sides change under one lock, so no thread sees a half-done transfer.
    pub fn transfer(&self, from: &str, to: &str, amount: i64) -> Result<(), String> {
        let mut b = self.balances.lock().unwrap();
        let have = b.get(from).copied().unwrap_or(0);
        if have < amount {
            return Err(format!("{from} has only {have}"));
        }
        *b.entry(from.to_string()).or_insert(0) -= amount;
        *b.entry(to.to_string()).or_insert(0) += amount;
        Ok(())
    }

    pub fn total(&self) -> i64 {
        self.balances.lock().unwrap().values().sum()
    }
}

/// Exercise: many readers or one writer.
#[derive(Clone, Default)]
pub struct Settings {
    inner: Arc<RwLock<HashMap<String, String>>>,
}

impl Settings {
    pub fn get(&self, key: &str) -> Option<String> {
        self.inner.read().unwrap().get(key).cloned()
    }

    pub fn set(&self, key: &str, value: &str) {
        self.inner.write().unwrap().insert(key.into(), value.into());
    }
}

fn main() {
    let bank = Bank::default();
    let handles: Vec<_> = (0..8)
        .map(|i| {
            let bank = bank.clone(); // clones the Arc, not the data
            thread::spawn(move || {
                for _ in 0..1000 {
                    bank.deposit(if i % 2 == 0 { "asha" } else { "ravi" }, 1);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "asha {} ravi {} total {}",
        bank.balance("asha"),
        bank.balance("ravi"),
        bank.total()
    );

    println!("transfer 500: {:?}", bank.transfer("asha", "ravi", 500));
    println!("transfer 9999: {:?}", bank.transfer("asha", "ravi", 9999));
    println!("total is still {}", bank.total());

    let counter = Mutex::new(0);
    {
        let mut n = counter.lock().unwrap();
        *n += 1;
    } // released here, before the next line
    println!("counter {}", counter.lock().unwrap());

    let settings = Settings::default();
    settings.set("theme", "dark");
    println!("theme = {:?}", settings.get("theme"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_deposits_add_up() {
        let bank = Bank::default();
        let hs: Vec<_> = (0..10)
            .map(|_| {
                let b = bank.clone();
                thread::spawn(move || (0..100).for_each(|_| b.deposit("x", 2)))
            })
            .collect();
        hs.into_iter().for_each(|h| h.join().unwrap());
        assert_eq!(bank.balance("x"), 2000);
    }

    #[test]
    fn transfers_keep_total() {
        let bank = Bank::default();
        bank.deposit("a", 100);
        assert!(bank.transfer("a", "b", 30).is_ok());
        assert!(bank.transfer("a", "b", 100).is_err());
        assert_eq!(
            (bank.balance("a"), bank.balance("b"), bank.total()),
            (70, 30, 100)
        );
    }

    #[test]
    fn poisoned_lock_still_gives_data() {
        let m = Arc::new(Mutex::new(5));
        let m2 = Arc::clone(&m);
        let _ = thread::spawn(move || {
            let _g = m2.lock().unwrap();
            panic!("worker failed while holding the lock");
        })
        .join();
        assert!(m.is_poisoned());
        let value = *m.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(value, 5);
    }

    #[test]
    fn settings_readers_and_writer() {
        let s = Settings::default();
        s.set("lang", "ta");
        let readers: Vec<_> = (0..4)
            .map(|_| {
                let s = s.clone();
                thread::spawn(move || s.get("lang"))
            })
            .collect();
        for r in readers {
            assert_eq!(r.join().unwrap(), Some("ta".to_string()));
        }
        s.set("lang", "en");
        assert_eq!(s.get("lang").as_deref(), Some("en"));
    }
}
