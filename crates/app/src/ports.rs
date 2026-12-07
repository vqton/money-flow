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
