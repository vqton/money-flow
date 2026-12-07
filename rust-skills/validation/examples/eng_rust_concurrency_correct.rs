use std::sync::{Arc, Mutex, mpsc};
use std::thread;

/// Single-writer actor pattern: owns mutable state without exposing locks to callers.
pub fn run_counter_actor(commands: Vec<i64>) -> i64 {
    let (tx, rx) = mpsc::channel::<i64>();
    let handle = thread::spawn(move || {
        let mut total: i64 = 0;
        while let Ok(delta) = rx.recv() {
            total = total.saturating_add(delta);
        }
        total
    });

    for cmd in commands {
        let _ = tx.send(cmd);
    }
    drop(tx); // Closes channel so the actor loop exits cleanly.
    handle.join().unwrap_or(0)
}

/// Scoped threads borrowing stack data without `Arc`.
pub fn parallel_sum(chunks: &[&[i64]]) -> i64 {
    let total = Arc::new(Mutex::new(0i64));
    thread::scope(|s| {
        for chunk in chunks {
            let total_ref = Arc::clone(&total);
            s.spawn(move || {
                let local: i64 = chunk.iter().sum();
                if let Ok(mut guard) = total_ref.lock() {
                    *guard = guard.saturating_add(local);
                }
            });
        }
    });
    total.lock().map(|g| *g).unwrap_or(0)
}
