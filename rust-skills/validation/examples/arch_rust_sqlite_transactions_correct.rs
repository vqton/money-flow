use std::sync::mpsc;
use std::thread;

/// Command envelope sent to a single-writer SQLite actor.
pub enum WriteCommand {
    AppendLog {
        entry: String,
        reply: mpsc::Sender<Result<(), String>>,
    },
}

/// Pure-`std` single-writer actor skeleton demonstrating serialized writes
/// (in `store-sqlite`, the worker thread owns `rusqlite::Connection` with `BEGIN IMMEDIATE`).
pub struct SingleWriterHandle {
    tx: mpsc::Sender<WriteCommand>,
}

impl SingleWriterHandle {
    pub fn spawn_in_memory() -> (Self, thread::JoinHandle<()>) {
        let (tx, rx) = mpsc::channel::<WriteCommand>();
        let handle = thread::spawn(move || {
            let mut committed_log: Vec<String> = Vec::new();
            while let Ok(cmd) = rx.recv() {
                match cmd {
                    WriteCommand::AppendLog { entry, reply } => {
                        // Represents atomic `BEGIN IMMEDIATE` -> execute -> `COMMIT`.
                        committed_log.push(entry);
                        let _ = reply.send(Ok(()));
                    }
                }
            }
        });
        (Self { tx }, handle)
    }

    pub fn append_sync(&self, entry: impl Into<String>) -> Result<(), String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(WriteCommand::AppendLog {
                entry: entry.into(),
                reply: reply_tx,
            })
            .map_err(|_| "writer actor stopped".to_string())?;
        reply_rx
            .recv()
            .map_err(|_| "writer actor dropped reply".to_string())?
    }
}
