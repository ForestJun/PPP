//! Lock-Free Concurrency Demo
//!
//! This module demonstrates modern concurrent data access using `crossbeam` utilities.
//! Lock-free structures reduce contention and improve scalability on multi-core systems
//! compared to traditional Mutex-based locking.

use crossbeam::queue::SegQueue;
use std::sync::Arc;
use std::thread;
use std::time::Instant;

pub fn run_demo() {
    println!("--- Lock-Free Concurrency (Crossbeam SegQueue) ---");

    let queue = Arc::new(SegQueue::new());
    let producer_count = 4;
    let items_per_producer = 100_000;

    let start = Instant::now();

    let mut handles = vec![];

    // Producers
    for _ in 0..producer_count {
        let q = queue.clone();
        handles.push(thread::spawn(move || {
            for i in 0..items_per_producer {
                q.push(i);
            }
        }));
    }

    // Consumer (runs concurrently)
    let q_consumer = queue.clone();
    let consumer_handle = thread::spawn(move || {
        let mut count = 0;
        loop {
            if let Some(_) = q_consumer.pop() {
                count += 1;
            } else if count == producer_count * items_per_producer {
                 break;
            }
        }
    });

    for h in handles {
        h.join().unwrap();
    }
    consumer_handle.join().unwrap();

    let duration = start.elapsed();
    println!("Processed {} items with lock-free queue in {:?}\n", producer_count * items_per_producer, duration);
}
