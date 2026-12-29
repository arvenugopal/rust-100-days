// Day 061: Async/await concepts
// An async fn returns a future; nothing runs until an executor polls it.
// std has Future, Context and Waker but no executor, so we write block_on.
use std::cell::RefCell;
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

/// Wakes the thread that is waiting in block_on.
struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// The smallest useful executor: poll the future, sleep until woken, repeat.
pub fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => thread::park(), // wait for wake() to unpark us
        }
    }
}

thread_local! {
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn log(msg: String) {
    LOG.with(|l| l.borrow_mut().push(msg));
}

pub fn take_log() -> Vec<String> {
    LOG.with(|l| std::mem::take(&mut *l.borrow_mut()))
}

/// Stand-in for a slow lookup (a database or a web call in real code).
pub async fn fetch_price(item: &str) -> u32 {
    log(format!("price of {item}"));
    match item {
        "pen" => 120,
        "notebook" => 450,
        _ => 0,
    }
}

/// Exercise: an async lookup used by another async fn.
pub async fn lookup_discount(code: &str) -> u32 {
    log(format!("discount {code}"));
    if code == "SAVE10" {
        10
    } else {
        0
    }
}

pub async fn apply_discount(total: u32, code: &str) -> u32 {
    let pct = lookup_discount(code).await;
    total - total * pct / 100
}

pub async fn checkout_total(items: &[&str], code: &str) -> u32 {
    let mut total = 0;
    for item in items {
        total += fetch_price(item).await; // each await runs that future to the end
    }
    apply_discount(total, code).await
}

fn main() {
    let future = checkout_total(&["pen", "notebook"], "SAVE10");
    println!("future created, log so far: {:?}", take_log());

    let total = block_on(future);
    println!("total {total}, log: {:?}", take_log());

    let answer = block_on(async {
        let a = fetch_price("pen").await;
        let b = fetch_price("pen").await;
        a + b
    });
    println!("async block gave {answer}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn futures_are_lazy() {
        take_log();
        let f = fetch_price("pen");
        assert!(take_log().is_empty(), "nothing runs before polling");
        assert_eq!(block_on(f), 120);
        assert_eq!(take_log(), vec!["price of pen"]);
    }

    #[test]
    fn awaits_run_in_order() {
        take_log();
        assert_eq!(block_on(checkout_total(&["notebook", "pen"], "none")), 570);
        assert_eq!(
            take_log(),
            vec!["price of notebook", "price of pen", "discount none"]
        );
    }

    #[test]
    fn discount_applies() {
        assert_eq!(
            block_on(checkout_total(&["notebook", "pen"], "SAVE10")),
            513
        );
        assert_eq!(block_on(apply_discount(1000, "x")), 1000);
    }
}
