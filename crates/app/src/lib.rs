//! Application layer: use-cases and port traits (`ADR-0010`: depends only on `domain`).

pub mod ap;
pub mod ar;
pub mod cash;
pub mod error;
pub mod gl;
pub mod inv_fa_cost;
pub mod ports;

pub use error::AppError;
pub use ports::{AuditSink, Clock, DocumentTextExtractor, ExtractedDocument, Sequencer};
