//! Single writer actor per SQLite database using `BEGIN IMMEDIATE` (`ADR-0009`).
//!
//! The actor applies **group commit**: jobs that are already queued when the writer wakes are
//! executed inside one `BEGIN IMMEDIATE` transaction and share a single `COMMIT` (one fsync under
//! `synchronous=FULL`). Each job runs in its own `SAVEPOINT`, so a failing job rolls back only its
//! own changes (including its audit rows) and never its neighbours. A job's caller is answered only
//! after the shared `COMMIT` has succeeded, so an acknowledged write is always durable.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use rusqlite::{Connection, Transaction, TransactionBehavior};

use crate::StoreError;
use crate::connection::{SqliteConfig, open_connection};

/// Upper bound on jobs per shared commit; bounds the latency a single batch can add.
const MAX_BATCH: usize = 64;

/// Name of the per-job savepoint inside a batch transaction.
const JOB_SAVEPOINT: &str = "writer_job";

/// Delivers a job's result to its caller once the batch commit outcome is known.
type Reply = Box<dyn FnOnce(Result<(), &str>) + Send + 'static>;

/// A queued write: `run` executes inside the shared batch transaction and returns its deferred
/// [`Reply`]; `abort` answers the caller when no transaction could be started.
struct WriteJob {
    run: Box<dyn FnOnce(&Transaction<'_>) -> Reply + Send + 'static>,
    abort: Box<dyn FnOnce(&str) + Send + 'static>,
}

/// Single-writer actor serializing all write transactions (`BEGIN IMMEDIATE`) for one DB.
pub struct WriterActor {
    tx: Option<Sender<WriteJob>>,
    handle: Option<JoinHandle<()>>,
    commits: Arc<AtomicU64>,
}

impl WriterActor {
    /// Spawns a dedicated writer thread for the SQLite database at `path`.
    pub fn spawn(path: PathBuf, cfg: SqliteConfig) -> Result<Self, StoreError> {
        let mut conn = open_connection(&path, &cfg)?;
        let (tx, rx) = mpsc::channel::<WriteJob>();
        let commits = Arc::new(AtomicU64::new(0));
        let worker_commits = Arc::clone(&commits);

        let handle = thread::spawn(move || {
            while let Ok(first) = rx.recv() {
                run_batch(&mut conn, first, &rx, &worker_commits);
            }
        });

        Ok(Self {
            tx: Some(tx),
            handle: Some(handle),
            commits,
        })
    }

    /// Number of successful shared `COMMIT`s issued so far (one per batch, not per job).
    pub fn commit_count(&self) -> u64 {
        self.commits.load(Ordering::Acquire)
    }

    /// Executes `f` atomically on the writer thread inside an immediate write transaction.
    ///
    /// `f` runs in its own savepoint: if it returns `Err`, only its changes are rolled back.
    /// The result is returned after the (possibly shared) `COMMIT` succeeded.
    pub fn write_immediate<F, T>(&self, f: F) -> Result<T, StoreError>
    where
        F: FnOnce(&Transaction<'_>) -> Result<T, StoreError> + Send + 'static,
        T: Send + 'static,
    {
        let sender = self.tx.as_ref().ok_or(StoreError::WriterClosed)?;
        let (resp_tx, resp_rx) = mpsc::sync_channel(1);
        let abort_tx = resp_tx.clone();
        let job = WriteJob {
            run: Box::new(move |tx: &Transaction<'_>| -> Reply {
                let outcome = run_in_savepoint(tx, f);
                Box::new(move |commit| {
                    let res = match (outcome, commit) {
                        (Ok(value), Ok(())) => Ok(value),
                        (Err(e), _) => Err(e),
                        (Ok(_), Err(msg)) => Err(StoreError::GroupCommitFailed(msg.to_owned())),
                    };
                    let _ = resp_tx.send(res);
                })
            }),
            abort: Box::new(move |msg: &str| {
                let _ = abort_tx.send(Err(StoreError::GroupCommitFailed(msg.to_owned())));
            }),
        };

        sender.send(job).map_err(|_| StoreError::WriterClosed)?;
        resp_rx.recv().map_err(|_| StoreError::WriterClosed)?
    }
}

/// Runs `f` inside a named savepoint; rolls back only `f`'s changes when it fails.
fn run_in_savepoint<F, T>(tx: &Transaction<'_>, f: F) -> Result<T, StoreError>
where
    F: FnOnce(&Transaction<'_>) -> Result<T, StoreError>,
{
    tx.execute_batch(&format!("SAVEPOINT {JOB_SAVEPOINT};"))?;
    match f(tx) {
        Ok(value) => {
            tx.execute_batch(&format!("RELEASE {JOB_SAVEPOINT};"))?;
            Ok(value)
        }
        Err(e) => {
            tx.execute_batch(&format!(
                "ROLLBACK TO {JOB_SAVEPOINT}; RELEASE {JOB_SAVEPOINT};"
            ))?;
            Err(e)
        }
    }
}

/// Executes `first` plus every job already queued (up to [`MAX_BATCH`]) under one commit.
fn run_batch(conn: &mut Connection, first: WriteJob, rx: &Receiver<WriteJob>, commits: &AtomicU64) {
    let tx = match conn.transaction_with_behavior(TransactionBehavior::Immediate) {
        Ok(tx) => tx,
        Err(e) => {
            // Could not begin: fail this job; queued jobs are picked up by the next batch.
            (first.abort)(&e.to_string());
            return;
        }
    };

    let mut replies: Vec<Reply> = Vec::with_capacity(MAX_BATCH);
    replies.push((first.run)(&tx));
    while replies.len() < MAX_BATCH {
        match rx.try_recv() {
            Ok(job) => replies.push((job.run)(&tx)),
            Err(_) => break,
        }
    }

    match tx.commit() {
        Ok(()) => {
            commits.fetch_add(1, Ordering::AcqRel);
            for reply in replies {
                reply(Ok(()));
            }
        }
        Err(e) => {
            let msg = e.to_string();
            for reply in replies {
                reply(Err(&msg));
            }
        }
    }
}

impl Drop for WriterActor {
    fn drop(&mut self) {
        // Close channel first so the worker loop terminates, then join cleanly.
        drop(self.tx.take());
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}
