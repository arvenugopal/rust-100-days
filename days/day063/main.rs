// Day 063: Async channels
// A single-threaded task executor (ready queue + wakers) and an async channel
// whose recv().await parks the task, not the thread.
use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

type Task = Pin<Box<dyn Future<Output = ()>>>;

/// Waking a task puts its id back on the ready queue.
struct TaskWaker {
    id: usize,
    ready: Arc<Mutex<VecDeque<usize>>>,
}

impl Wake for TaskWaker {
    fn wake(self: Arc<Self>) {
        self.ready.lock().unwrap().push_back(self.id);
    }
}

#[derive(Default)]
pub struct Executor {
    tasks: Vec<Option<Task>>,
    ready: Arc<Mutex<VecDeque<usize>>>,
    pub polls: usize,
}

impl Executor {
    pub fn spawn(&mut self, fut: impl Future<Output = ()> + 'static) {
        let id = self.tasks.len();
        self.tasks.push(Some(Box::pin(fut)));
        self.ready.lock().unwrap().push_back(id);
    }

    /// Runs until no task is ready. Finished tasks are dropped.
    pub fn run(&mut self) {
        loop {
            let next = self.ready.lock().unwrap().pop_front();
            let Some(id) = next else { break };
            let Some(task) = self.tasks[id].as_mut() else {
                continue;
            };
            let waker = Waker::from(Arc::new(TaskWaker {
                id,
                ready: Arc::clone(&self.ready),
            }));
            self.polls += 1;
            if task
                .as_mut()
                .poll(&mut Context::from_waker(&waker))
                .is_ready()
            {
                self.tasks[id] = None;
            }
        }
    }

    pub fn unfinished(&self) -> usize {
        self.tasks.iter().filter(|t| t.is_some()).count()
    }
}

struct Shared<T> {
    queue: VecDeque<T>,
    senders: usize,
    waiting: Option<Waker>,
}

pub struct Sender<T>(Rc<RefCell<Shared<T>>>);
pub struct Receiver<T>(Rc<RefCell<Shared<T>>>);

pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let shared = Rc::new(RefCell::new(Shared {
        queue: VecDeque::new(),
        senders: 1,
        waiting: None,
    }));
    (Sender(Rc::clone(&shared)), Receiver(shared))
}

impl<T> Sender<T> {
    pub fn send(&self, value: T) {
        let mut s = self.0.borrow_mut();
        s.queue.push_back(value);
        if let Some(w) = s.waiting.take() {
            w.wake(); // the receiver was waiting: schedule it
        }
    }
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        self.0.borrow_mut().senders += 1;
        Sender(Rc::clone(&self.0))
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        let mut s = self.0.borrow_mut();
        s.senders -= 1;
        let closed_waiter = if s.senders == 0 {
            s.waiting.take()
        } else {
            None
        };
        if let Some(w) = closed_waiter {
            w.wake(); // let the receiver see that the channel closed
        }
    }
}

impl<T> Receiver<T> {
    pub fn recv(&self) -> Recv<'_, T> {
        Recv(self)
    }
    /// Exercise: messages waiting to be read.
    pub fn len(&self) -> usize {
        self.0.borrow().queue.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

pub struct Recv<'a, T>(&'a Receiver<T>);

impl<T> Future for Recv<'_, T> {
    type Output = Option<T>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<T>> {
        let mut s = (self.0).0.borrow_mut();
        if let Some(v) = s.queue.pop_front() {
            Poll::Ready(Some(v))
        } else if s.senders == 0 {
            Poll::Ready(None) // closed and empty
        } else {
            s.waiting = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

/// Lets other tasks run once.
pub async fn yield_now() {
    let mut yielded = false;
    std::future::poll_fn(|cx| {
        if yielded {
            Poll::Ready(())
        } else {
            yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    })
    .await
}

pub fn run_shop(orders_a: Vec<u32>, orders_b: Vec<u32>) -> (u32, Vec<String>) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let total = Rc::new(RefCell::new(0));
    let (tx, rx) = channel::<(&'static str, u32)>();
    let mut ex = Executor::default();

    for (name, orders) in [("shop-a", orders_a), ("shop-b", orders_b)] {
        let tx = tx.clone();
        ex.spawn(async move {
            for amount in orders {
                tx.send((name, amount));
                yield_now().await;
            }
        });
    }
    drop(tx); // only the producers hold senders now

    let (log2, total2) = (Rc::clone(&log), Rc::clone(&total));
    ex.spawn(async move {
        while let Some((from, amount)) = rx.recv().await {
            log2.borrow_mut().push(format!("{from}:{amount}"));
            *total2.borrow_mut() += amount;
        }
        log2.borrow_mut().push("closed".into());
    });
    ex.run();
    assert_eq!(ex.unfinished(), 0);
    let total = *total.borrow();
    let log = log.borrow().clone();
    (total, log)
}

fn main() {
    let (total, log) = run_shop(vec![120, 450], vec![99, 10, 5]);
    println!("total {total}");
    println!("arrival order: {log:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consumer_gets_everything_then_none() {
        let (total, log) = run_shop(vec![1, 2], vec![3]);
        assert_eq!(total, 6);
        assert_eq!(log.len(), 4);
        assert_eq!(log.last().unwrap(), "closed");
    }

    #[test]
    fn producers_take_turns() {
        let (_, log) = run_shop(vec![1, 2], vec![7, 8]);
        assert_eq!(log[..4], ["shop-a:1", "shop-b:7", "shop-a:2", "shop-b:8"]);
    }

    #[test]
    fn waiting_messages_counted() {
        let (tx, rx) = channel();
        for i in 0..3 {
            tx.send(i);
        }
        assert_eq!(rx.len(), 3);
        drop(tx);
        let got = Rc::new(RefCell::new(Vec::new()));
        let g = Rc::clone(&got);
        let mut ex = Executor::default();
        ex.spawn(async move {
            while let Some(v) = rx.recv().await {
                g.borrow_mut().push(v);
            }
        });
        ex.run();
        assert_eq!(*got.borrow(), vec![0, 1, 2]);
    }

    #[test]
    fn executor_polls_only_woken_tasks() {
        let mut ex = Executor::default();
        ex.spawn(async {});
        ex.spawn(async {
            yield_now().await;
        });
        ex.run();
        assert_eq!(ex.polls, 3); // 1 for the first task, 2 for the one that yields
    }
}
