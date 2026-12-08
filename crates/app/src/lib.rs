//! Application layer: use-cases and port traits (`ADR-0010`: depends only on `domain`).

pub mod cash;
pub mod error;
pub mod gl;
pub mod ports;

pub use error::AppError;
pub use ports::{AuditSink, Clock, DocumentTextExtractor, ExtractedDocument, Sequencer};
