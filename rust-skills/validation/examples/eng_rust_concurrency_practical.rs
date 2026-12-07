use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

pub fn run_until_stopped(iterations: usize) -> usize {
    let stop = Arc::new(AtomicBool::new(false));
    let worker_stop = Arc::clone(&stop);

    let handle = thread::spawn(move || {
        let mut count = 0;
        while !worker_stop.load(Ordering::Acquire) && count < iterations {
            count += 1;
        }
        count
    });

    let completed = handle.join().unwrap_or(0);
    stop.store(true, Ordering::Release);
    completed
}
