// Day 064: Timeouts & cancellation
// A timeout races the work against a timer. Dropping a future cancels it (its
// Drop still runs). A shared flag gives a polite stop between steps.
use std::cell::RefCell;
use std::future::Future;
use std::pin::{pin, Pin};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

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

/// Finishes once the deadline has passed.
pub struct Sleep {
    deadline: Instant,
    timer_started: bool,
}

pub fn sleep(d: Duration) -> Sleep {
    Sleep {
        deadline: Instant::now() + d,
        timer_started: false,
    }
}

impl Future for Sleep {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let now = Instant::now();
        if now >= self.deadline {
            return Poll::Ready(());
        }
        if !self.timer_started {
            self.timer_started = true;
            let waker = cx.waker().clone();
            let wait = self.deadline - now;
            thread::spawn(move || {
                thread::sleep(wait);
                waker.wake(); // tell the executor to poll us again
            });
        }
        Poll::Pending
    }
}

#[derive(Debug, PartialEq)]
pub struct Elapsed;

pub struct Timeout<F> {
    work: Pin<Box<F>>,
    timer: Sleep,
}

pub fn timeout<F: Future>(limit: Duration, work: F) -> Timeout<F> {
    Timeout {
        work: Box::pin(work),
        timer: sleep(limit),
    }
}

impl<F: Future> Future for Timeout<F> {
    type Output = Result<F::Output, Elapsed>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if let Poll::Ready(v) = self.work.as_mut().poll(cx) {
            return Poll::Ready(Ok(v));
        }
        match Pin::new(&mut self.timer).poll(cx) {
            Poll::Ready(()) => Poll::Ready(Err(Elapsed)), // work is dropped with self
            Poll::Pending => Poll::Pending,
        }
    }
}

/// Records its clean-up, so we can see cancellation happen.
pub struct Job {
    pub name: &'static str,
    pub log: Rc<RefCell<Vec<String>>>,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.log
            .borrow_mut()
            .push(format!("{} cleaned up", self.name));
    }
}

pub async fn slow_report(job: Job, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    format!("{} finished", job.name)
}

#[derive(Clone, Default)]
pub struct CancelFlag(Arc<AtomicBool>);

impl CancelFlag {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Stops politely between steps when the flag is set.
pub async fn count_until_cancelled(flag: CancelFlag, max: u32) -> u32 {
    let mut done = 0;
    while done < max && !flag.is_cancelled() {
        sleep(Duration::from_millis(2)).await;
        done += 1;
    }
    done
}

#[derive(Debug, PartialEq)]
pub enum Either<A, B> {
    Left(A),
    Right(B),
}

/// Exercise: whichever finishes first wins; the other is dropped.
pub async fn race<A: Future, B: Future>(a: A, b: B) -> Either<A::Output, B::Output> {
    let mut a = pin!(a);
    let mut b = pin!(b);
    std::future::poll_fn(move |cx| {
        if let Poll::Ready(v) = a.as_mut().poll(cx) {
            return Poll::Ready(Either::Left(v));
        }
        if let Poll::Ready(v) = b.as_mut().poll(cx) {
            return Poll::Ready(Either::Right(v));
        }
        Poll::Pending
    })
    .await
}

fn main() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let fast = Job {
        name: "daily",
        log: Rc::clone(&log),
    };
    let slow = Job {
        name: "yearly",
        log: Rc::clone(&log),
    };

    println!(
        "{:?}",
        block_on(timeout(Duration::from_millis(200), slow_report(fast, 5)))
    );
    println!(
        "{:?}",
        block_on(timeout(Duration::from_millis(10), slow_report(slow, 500)))
    );
    println!("log: {:?}", log.borrow());

    let flag = CancelFlag::default();
    let stopper = flag.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(15));
        stopper.cancel();
    });
    let done = block_on(count_until_cancelled(flag, 1000));
    println!("counted {done} steps before the cancel flag was set");

    let winner = block_on(race(sleep(Duration::from_millis(30)), async {
        sleep(Duration::from_millis(5)).await;
        "quick one"
    }));
    println!("race: {winner:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleep_waits_at_least_the_duration() {
        let start = Instant::now();
        block_on(sleep(Duration::from_millis(20)));
        assert!(start.elapsed() >= Duration::from_millis(20));
    }

    #[test]
    fn work_within_limit_returns_ok() {
        assert_eq!(
            block_on(timeout(Duration::from_millis(500), async { 7 })),
            Ok(7)
        );
    }

    #[test]
    fn timeout_cancels_and_cleans_up() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let job = Job {
            name: "big",
            log: Rc::clone(&log),
        };
        let start = Instant::now();
        let r = block_on(timeout(Duration::from_millis(10), slow_report(job, 2_000)));
        assert_eq!(r, Err(Elapsed));
        assert!(
            start.elapsed() < Duration::from_millis(1_000),
            "did not wait for the job"
        );
        assert_eq!(*log.borrow(), vec!["big cleaned up"]);
    }

    #[test]
    fn flag_stops_between_steps() {
        let flag = CancelFlag::default();
        flag.cancel();
        assert_eq!(block_on(count_until_cancelled(flag, 10)), 0);
        assert_eq!(block_on(count_until_cancelled(CancelFlag::default(), 3)), 3);
    }

    #[test]
    fn race_picks_the_faster() {
        let r = block_on(race(
            sleep(Duration::from_millis(200)),
            sleep(Duration::from_millis(5)),
        ));
        assert_eq!(r, Either::Right(()));
        let r = block_on(race(async { 1 }, sleep(Duration::from_millis(50))));
        assert_eq!(r, Either::Left(1));
    }
}
