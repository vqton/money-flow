//! Application layer: use-cases and port traits (`ADR-0010`: depends only on `domain`).

pub mod ports;

pub use ports::{AuditSink, Clock, Sequencer};
