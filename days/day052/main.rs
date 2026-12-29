// Day 052: Message passing (mpsc)
// Channels move values from producer threads to one consumer. When all senders
// are dropped, the receiver's loop ends by itself.
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Three producers each send their id * 10 + 0..3; the receiver collects all.
pub fn produce_and_collect() -> Vec<u32> {
    let (tx, rx) = mpsc::channel();
    for id in 1..=3 {
        let tx = tx.clone();
        thread::spawn(move || {
            for i in 0..3 {
                tx.send(id * 10 + i).unwrap();
            }
        });
    }
    drop(tx); // otherwise the loop below would wait for this sender forever
    let mut got: Vec<u32> = rx.iter().collect();
    got.sort();
    got
}

/// A small worker pool: jobs out on one channel, results back on another.
pub fn worker_pool(words: &[&str], workers: usize) -> Vec<(String, usize)> {
    let (job_tx, job_rx) = mpsc::channel::<String>();
    let (res_tx, res_rx) = mpsc::channel();
    let job_rx = Arc::new(Mutex::new(job_rx)); // one receiver shared by the workers

    for _ in 0..workers {
        let job_rx = Arc::clone(&job_rx);
        let res_tx = res_tx.clone();
        thread::spawn(move || loop {
            let job = job_rx.lock().unwrap().recv();
            match job {
                Ok(word) => {
                    let len = word.chars().count();
                    res_tx.send((word, len)).unwrap();
                }
                Err(_) => break, // channel closed: no more jobs
            }
        });
    }
    drop(res_tx);
    for w in words {
        job_tx.send(w.to_string()).unwrap();
    }
    drop(job_tx);

    let mut results: Vec<(String, usize)> = res_rx.iter().collect();
    results.sort();
    results
}

/// A bounded channel makes a fast sender wait for a slow receiver.
pub fn bounded_demo() -> Vec<u32> {
    let (tx, rx) = mpsc::sync_channel(2);
    let producer = thread::spawn(move || {
        for i in 0..5 {
            tx.send(i).unwrap(); // waits when 2 messages are already queued
        }
    });
    let mut seen = Vec::new();
    for v in rx {
        thread::sleep(Duration::from_millis(2)); // slow consumer
        seen.push(v);
    }
    producer.join().unwrap();
    seen
}

/// Exercise: two-stage pipeline (uppercase, then keep words longer than 3).
pub fn pipeline(words: &[&str]) -> Vec<String> {
    let (tx1, rx1) = mpsc::channel::<String>();
    let (tx2, rx2) = mpsc::channel::<String>();
    let stage1 = {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        thread::spawn(move || {
            for w in words {
                tx1.send(w.to_uppercase()).unwrap();
            }
        })
    };
    let stage2 = thread::spawn(move || {
        for w in rx1 {
            if w.chars().count() > 3 {
                tx2.send(w).unwrap();
            }
        }
    });
    let out: Vec<String> = rx2.iter().collect();
    stage1.join().unwrap();
    stage2.join().unwrap();
    out
}

fn main() {
    println!("collected: {:?}", produce_and_collect());
    println!("lengths: {:?}", worker_pool(&["tea", "coffee", "milk"], 2));
    println!("bounded: {:?}", bounded_demo());
    println!(
        "pipeline: {:?}",
        pipeline(&["go", "rust", "is", "really", "fun"])
    );

    let (tx, rx) = mpsc::channel::<u8>();
    println!("try_recv on empty: {:?}", rx.try_recv());
    drop(tx);
    println!("recv after senders dropped: {:?}", rx.recv());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_messages_arrive() {
        assert_eq!(
            produce_and_collect(),
            vec![10, 11, 12, 20, 21, 22, 30, 31, 32]
        );
    }

    #[test]
    fn pool_processes_every_job() {
        let r = worker_pool(&["a", "bb", "ccc", "dddd"], 3);
        assert_eq!(r.len(), 4);
        assert_eq!(r[3], ("dddd".to_string(), 4));
    }

    #[test]
    fn bounded_keeps_order() {
        assert_eq!(bounded_demo(), vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn pipeline_filters_in_order() {
        assert_eq!(
            pipeline(&["go", "rust", "is", "really"]),
            vec!["RUST", "REALLY"]
        );
        assert!(pipeline(&[]).is_empty());
    }

    #[test]
    fn timeout_when_nothing_comes() {
        let (_tx, rx) = mpsc::channel::<u8>();
        assert!(rx.recv_timeout(Duration::from_millis(10)).is_err());
    }
}
