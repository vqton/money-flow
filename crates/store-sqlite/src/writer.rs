//! Single writer actor skeleton per SQLite database using `BEGIN IMMEDIATE` (`ADR-0009`).

use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

use rusqlite::{Connection, Transaction, TransactionBehavior};

use crate::StoreError;
use crate::connection::{SqliteConfig, open_connection};

type WriteJob = Box<dyn FnOnce(&mut Connection) + Send + 'static>;

/// Single-writer actor serializing all write transactions (`BEGIN IMMEDIATE`) for one DB.
pub struct WriterActor {
    tx: Option<Sender<WriteJob>>,
    handle: Option<JoinHandle<()>>,
}

impl WriterActor {
    /// Spawns a dedicated writer thread for the SQLite database at `path`.
    pub fn spawn(path: PathBuf, cfg: SqliteConfig) -> Result<Self, StoreError> {
        let mut conn = open_connection(&path, &cfg)?;
        let (tx, rx) = mpsc::channel::<WriteJob>();

        let handle = thread::spawn(move || {
            while let Ok(job) = rx.recv() {
                job(&mut conn);
            }
        });

        Ok(Self {
            tx: Some(tx),
            handle: Some(handle),
        })
    }

    /// Executes `f` inside an immediate write transaction (`BEGIN IMMEDIATE`) on the writer thread.
    pub fn write_immediate<F, T>(&self, f: F) -> Result<T, StoreError>
    where
        F: FnOnce(&Transaction<'_>) -> Result<T, StoreError> + Send + 'static,
        T: Send + 'static,
    {
        let sender = self.tx.as_ref().ok_or(StoreError::WriterClosed)?;
        let (resp_tx, resp_rx) = mpsc::sync_channel(1);
        let job: WriteJob = Box::new(move |conn: &mut Connection| {
            let res = (|| {
                let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
                let out = f(&tx)?;
                tx.commit()?;
                Ok(out)
            })();
            let _ = resp_tx.send(res);
        });

        sender.send(job).map_err(|_| StoreError::WriterClosed)?;
        resp_rx.recv().map_err(|_| StoreError::WriterClosed)?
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
