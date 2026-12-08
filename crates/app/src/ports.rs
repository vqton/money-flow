//! Application port traits (implementations live in adapter crates).

use domain::{AccountingError, CompanyId, UserId};

/// Server-assigned time source (`ADR-0009` §3.2: domain never reads device clock).
pub trait Clock: Send + Sync {
    /// Returns the current server UTC timestamp formatted as RFC 3339.
    fn now_rfc3339(&self) -> String;
}

/// Gap-free official voucher number allocator (`ADR-0009` §3.2).
pub trait Sequencer: Send + Sync {
    /// Allocates the next gap-free official voucher number inside the posting transaction.
    fn next_voucher_number(
        &self,
        company_id: CompanyId,
        voucher_type: &str,
        year: i32,
        month: u8,
    ) -> Result<String, AccountingError>;
}

/// Atomic audit log sink (`AGENTS.md` §4.4).
pub trait AuditSink: Send + Sync {
    /// Records an immutable audit event.
    fn record(
        &self,
        company_id: Option<CompanyId>,
        actor: UserId,
        action: &str,
        entity_type: &str,
        entity_id: &str,
        details: &str,
    ) -> Result<(), AccountingError>;
}

/// Result of extracting readable Markdown from an unstructured attachment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedDocument {
    /// Clean Markdown text produced by the extractor.
    pub markdown: String,
    /// Extractor identifier (e.g. `"markitdown"`).
    pub extractor: String,
}

/// Optional port for converting unstructured attachments (PDF/DOCX/XLSX/MSG) into Markdown.
pub trait DocumentTextExtractor: Send + Sync {
    /// Converts `bytes` (tagged with original `filename` for format detection) into Markdown.
    ///
    /// # Errors
    ///
    /// Returns [`crate::AppError::Validation`] if the filename/extension/size is invalid or
    /// [`crate::AppError::Storage`] if the extractor backend is disabled or fails.
    fn extract_markdown(
        &self,
        filename: &str,
        bytes: &[u8],
    ) -> Result<ExtractedDocument, crate::AppError>;
}
