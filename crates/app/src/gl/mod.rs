//! General Ledger (`GL`) application module, use-cases, and service facade.

pub mod dto;
pub mod periods;
pub mod ports;
pub mod validation;
pub mod vouchers;

use std::sync::Arc;

use crate::error::AppError;
use crate::ports::Clock;

pub use dto::{
    ActorContext, ClosePeriodInput, CreateDraftInput, CreateDraftLineInput, PeriodOutput,
    PostVoucherInput, ReopenPeriodInput, VoidVoucherInput, VoucherOutput,
};
pub use periods::{close_period, reopen_period};
pub use ports::{
    CompanyGlConfig, GlTx, GlUnitOfWork, StoredPeriod, StoredVoucher, StoredVoucherLine,
};
pub use vouchers::{create_draft, post_voucher, void_voucher};

/// Object-safe General Ledger use-case facade for interface adapters (`crates/api`).
pub trait GlUseCases: Send + Sync {
    /// Creates an unposted `DRAFT` voucher.
    ///
    /// # Errors
    ///
    /// Propagates [`AppError`] on RBAC, validation, domain, or storage failures.
    fn create_draft(
        &self,
        actor: ActorContext,
        input: CreateDraftInput,
    ) -> Result<VoucherOutput, AppError>;

    /// Posts an existing `DRAFT` voucher to the general ledger.
    ///
    /// # Errors
    ///
    /// Propagates [`AppError`] on RBAC/SoD, period-lock, validation, domain, conflict, or storage failures.
    fn post_voucher(
        &self,
        actor: ActorContext,
        input: PostVoucherInput,
    ) -> Result<VoucherOutput, AppError>;

    /// Non-destructively voids a `POSTED` voucher.
    ///
    /// # Errors
    ///
    /// Propagates [`AppError`] on RBAC/SoD, period-lock, validation, domain, conflict, or storage failures.
    fn void_voucher(
        &self,
        actor: ActorContext,
        input: VoidVoucherInput,
    ) -> Result<VoucherOutput, AppError>;

    /// Closes an open accounting period.
    ///
    /// # Errors
    ///
    /// Propagates [`AppError`] on RBAC, validation, domain, not-found, or storage failures.
    fn close_period(
        &self,
        actor: ActorContext,
        input: ClosePeriodInput,
    ) -> Result<PeriodOutput, AppError>;

    /// Reopens a closed accounting period with a mandatory reason.
    ///
    /// # Errors
    ///
    /// Propagates [`AppError`] on RBAC, validation, domain, not-found, or storage failures.
    fn reopen_period(
        &self,
        actor: ActorContext,
        input: ReopenPeriodInput,
    ) -> Result<PeriodOutput, AppError>;
}

/// Concrete [`GlUseCases`] service backed by a [`GlUnitOfWork`] and server [`Clock`].
pub struct GlService<U: GlUnitOfWork> {
    uow: U,
    clock: Arc<dyn Clock>,
}

impl<U: GlUnitOfWork> GlService<U> {
    /// Constructs a new [`GlService`] from a unit-of-work and server clock.
    #[must_use]
    pub fn new(uow: U, clock: Arc<dyn Clock>) -> Self {
        Self { uow, clock }
    }
}

impl<U: GlUnitOfWork> GlUseCases for GlService<U> {
    fn create_draft(
        &self,
        actor: ActorContext,
        input: CreateDraftInput,
    ) -> Result<VoucherOutput, AppError> {
        vouchers::create_draft(&self.uow, &self.clock, actor, input)
    }

    fn post_voucher(
        &self,
        actor: ActorContext,
        input: PostVoucherInput,
    ) -> Result<VoucherOutput, AppError> {
        vouchers::post_voucher(&self.uow, &self.clock, actor, input)
    }

    fn void_voucher(
        &self,
        actor: ActorContext,
        input: VoidVoucherInput,
    ) -> Result<VoucherOutput, AppError> {
        vouchers::void_voucher(&self.uow, &self.clock, actor, input)
    }

    fn close_period(
        &self,
        actor: ActorContext,
        input: ClosePeriodInput,
    ) -> Result<PeriodOutput, AppError> {
        periods::close_period(&self.uow, &self.clock, actor, input)
    }

    fn reopen_period(
        &self,
        actor: ActorContext,
        input: ReopenPeriodInput,
    ) -> Result<PeriodOutput, AppError> {
        periods::reopen_period(&self.uow, &self.clock, actor, input)
    }
}
