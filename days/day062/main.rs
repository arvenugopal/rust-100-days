// Day 062: Futures & polling
// A Future is polled until it returns Ready. Pending is only allowed after
// arranging a wake-up. Join polls two futures so their waits overlap.
use std::cell::RefCell;
use std::future::Future;
use std::pin::{pin, Pin};
use std::rc::Rc;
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

/// Pending once (after asking to be polled again), then Ready.
pub struct YieldNow {
    yielded: bool,
}

pub fn yield_now() -> YieldNow {
    YieldNow { yielded: false }
}

impl Future for YieldNow {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.yielded {
            Poll::Ready(())
        } else {
            self.yielded = true;
            cx.waker().wake_by_ref(); // without this, nobody would poll us again
            Poll::Pending
        }
    }
}

/// Wraps a future and counts its polls.
pub struct Counted<F> {
    inner: Pin<Box<F>>,
    pub polls: Rc<RefCell<u32>>,
}

impl<F: Future> Future for Counted<F> {
    type Output = F::Output;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        *self.polls.borrow_mut() += 1;
        self.inner.as_mut().poll(cx)
    }
}

pub fn counted<F: Future>(f: F) -> (Counted<F>, Rc<RefCell<u32>>) {
    let polls = Rc::new(RefCell::new(0));
    (
        Counted {
            inner: Box::pin(f),
            polls: Rc::clone(&polls),
        },
        polls,
    )
}

/// Some(value) when ready, None when still pending.
fn ready<T>(p: Poll<T>) -> Option<T> {
    match p {
        Poll::Ready(v) => Some(v),
        Poll::Pending => None,
    }
}

/// Polls both futures; finishes when both have finished.
pub struct Join<A: Future, B: Future> {
    a: Pin<Box<A>>,
    b: Pin<Box<B>>,
    ra: Option<A::Output>,
    rb: Option<B::Output>,
}

pub fn join<A: Future, B: Future>(a: A, b: B) -> Join<A, B> {
    Join {
        a: Box::pin(a),
        b: Box::pin(b),
        ra: None,
        rb: None,
    }
}

impl<A: Future, B: Future> Future for Join<A, B>
where
    A::Output: Unpin,
    B::Output: Unpin,
{
    type Output = (A::Output, B::Output);
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut(); // fine: every field is Unpin
        if this.ra.is_none() {
            this.ra = ready(this.a.as_mut().poll(cx));
        }
        if this.rb.is_none() {
            this.rb = ready(this.b.as_mut().poll(cx));
        }
        match (this.ra.take(), this.rb.take()) {
            (Some(a), Some(b)) => Poll::Ready((a, b)),
            (a, b) => {
                this.ra = a;
                this.rb = b;
                Poll::Pending
            }
        }
    }
}

/// Exercise: wait for every future, keep the original order.
pub struct JoinAll<T> {
    futures: Vec<Pin<Box<dyn Future<Output = T>>>>,
    results: Vec<Option<T>>,
}

pub fn join_all<T>(futures: Vec<Pin<Box<dyn Future<Output = T>>>>) -> JoinAll<T> {
    let results = futures.iter().map(|_| None).collect();
    JoinAll { futures, results }
}

impl<T: Unpin> Future for JoinAll<T> {
    type Output = Vec<T>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Vec<T>> {
        let this = self.get_mut();
        for (f, slot) in this.futures.iter_mut().zip(this.results.iter_mut()) {
            if slot.is_none() {
                *slot = ready(f.as_mut().poll(cx));
            }
        }
        if this.results.iter().all(Option::is_some) {
            Poll::Ready(this.results.iter_mut().map(|r| r.take().unwrap()).collect())
        } else {
            Poll::Pending
        }
    }
}

/// Logs name1, name2 ... and yields between steps.
pub async fn step_task(name: &'static str, steps: u32, log: Rc<RefCell<Vec<String>>>) -> u32 {
    for i in 1..=steps {
        log.borrow_mut().push(format!("{name}{i}"));
        yield_now().await;
    }
    steps
}

fn main() {
    let (f, polls) = counted(async {
        yield_now().await;
        yield_now().await;
        "done"
    });
    println!("result {:?} after {} polls", block_on(f), polls.borrow());

    let log = Rc::new(RefCell::new(Vec::new()));
    let out = block_on(join(
        step_task("a", 3, Rc::clone(&log)),
        step_task("b", 2, Rc::clone(&log)),
    ));
    println!("join returned {out:?}");
    println!("steps took turns: {:?}", log.borrow());

    let log2 = Rc::new(RefCell::new(Vec::new()));
    let all = block_on(join_all(vec![
        Box::pin(step_task("x", 2, Rc::clone(&log2))),
        Box::pin(step_task("y", 1, Rc::clone(&log2))),
    ]));
    println!("join_all {all:?}, log {:?}", log2.borrow());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yield_now_needs_two_polls() {
        let (f, polls) = counted(yield_now());
        block_on(f);
        assert_eq!(*polls.borrow(), 2);
    }

    #[test]
    fn ready_future_needs_one_poll() {
        let (f, polls) = counted(async { 5 });
        assert_eq!(block_on(f), 5);
        assert_eq!(*polls.borrow(), 1);
    }

    #[test]
    fn join_interleaves() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let r = block_on(join(
            step_task("a", 3, log.clone()),
            step_task("b", 2, log.clone()),
        ));
        assert_eq!(r, (3, 2));
        assert_eq!(*log.borrow(), vec!["a1", "b1", "a2", "b2", "a3"]);
    }

    #[test]
    fn join_all_keeps_order() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let futures: Vec<Pin<Box<dyn Future<Output = u32>>>> = vec![
            Box::pin(step_task("p", 3, log.clone())),
            Box::pin(step_task("q", 1, log.clone())),
            Box::pin(step_task("r", 2, log.clone())),
        ];
        assert_eq!(block_on(join_all(futures)), vec![3, 1, 2]);
        assert_eq!(log.borrow()[..3], ["p1", "q1", "r1"]);
    }
}
