#![allow(dead_code)]

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use app::gl::dto::ActorContext;
use app::gl::ports::{CompanyGlConfig, GlTx, GlUnitOfWork, StoredPeriod, StoredVoucher};
use app::{AppError, Clock};
use domain::auth::Role;
use domain::gl::VoucherStatus;
use domain::gl::account::AccountingRegime;
use domain::{CompanyId, Money, UserId, VoucherId};

pub fn test_uuid<U: std::str::FromStr>(n: u128) -> U
where
    <U as std::str::FromStr>::Err: std::fmt::Debug,
{
    let hex = format!("{n:032x}");
    let hyphenated = format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    );
    hyphenated.parse().expect("valid hyphenated uuid")
}

pub fn company_id(n: u128) -> CompanyId {
    CompanyId::new(&format!("010123456{n}"))
}

pub fn user_id(n: u128) -> UserId {
    UserId(test_uuid(n))
}

pub fn voucher_id(n: u128) -> VoucherId {
    VoucherId(test_uuid(n))
}

pub fn money(raw: &str) -> Money {
    Money::parse_exact(raw).expect("valid test decimal")
}

pub fn actor(company: CompanyId, user: UserId, role: Role) -> ActorContext {
    ActorContext {
        company_id: company,
        user_id: user,
        role,
    }
}

#[derive(Debug, Clone)]
pub struct FakeClock {
    current: Arc<Mutex<String>>,
}

impl FakeClock {
    pub fn new(initial: &str) -> Self {
        Self {
            current: Arc::new(Mutex::new(initial.to_owned())),
        }
    }

    pub fn set(&self, timestamp: &str) {
        let mut guard = self.current.lock().expect("clock lock");
        *guard = timestamp.to_owned();
    }
}

impl Clock for FakeClock {
    fn now_rfc3339(&self) -> String {
        self.current.lock().expect("clock lock").clone()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditRecord {
    pub company_id: Option<CompanyId>,
    pub actor: UserId,
    pub action: String,
    pub entity_type: String,
    pub entity_id: String,
    pub details: String,
}

#[derive(Debug, Clone, Default)]
struct FakeGlState {
    companies: HashMap<CompanyId, CompanyGlConfig>,
    accounts: HashSet<(CompanyId, String)>,
    vouchers: HashMap<(CompanyId, VoucherId), StoredVoucher>,
    periods: HashMap<(CompanyId, i32, u8), StoredPeriod>,
    sequences: HashMap<(CompanyId, String, i32, u8), u32>,
    next_voucher_seq: u128,
    audit_logs: Vec<AuditRecord>,
    fail_audit_on_action: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct FakeGlUow {
    state: Arc<Mutex<FakeGlState>>,
}

impl FakeGlUow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_seeded_company(company: CompanyId, approval_threshold: Option<Money>) -> Self {
        let uow = Self::new();
        uow.seed_company(CompanyGlConfig {
            company_id: company,
            regime: AccountingRegime::Tt99_2025,
            functional_currency: "VND".to_owned(),
            approval_threshold,
        });
        uow.seed_accounts(
            company,
            &["1111", "1121", "1122", "131", "331", "5111", "642"],
        );
        uow
    }

    pub fn seed_company(&self, config: CompanyGlConfig) {
        self.seed_company_under_key(config.company_id, config);
    }

    pub fn seed_company_under_key(&self, key: CompanyId, config: CompanyGlConfig) {
        let mut guard = self.state.lock().expect("uow lock");
        guard.companies.insert(key, config);
    }

    pub fn seed_accounts(&self, company: CompanyId, codes: &[&str]) {
        let mut guard = self.state.lock().expect("uow lock");
        for code in codes {
            guard.accounts.insert((company, (*code).to_owned()));
        }
    }

    pub fn remove_account(&self, company: CompanyId, code: &str) {
        let mut guard = self.state.lock().expect("uow lock");
        guard.accounts.remove(&(company, code.to_owned()));
    }

    pub fn insert_raw_voucher(&self, key_company: CompanyId, voucher: StoredVoucher) {
        let mut guard = self.state.lock().expect("uow lock");
        guard.vouchers.insert((key_company, voucher.id), voucher);
    }

    pub fn insert_raw_period(&self, key_company: CompanyId, period: StoredPeriod) {
        let mut guard = self.state.lock().expect("uow lock");
        guard.periods.insert(
            (key_company, period.period.year, period.period.month),
            period,
        );
    }

    pub fn get_voucher(&self, company: CompanyId, id: VoucherId) -> Option<StoredVoucher> {
        let guard = self.state.lock().expect("uow lock");
        guard.vouchers.get(&(company, id)).cloned()
    }

    pub fn voucher_count(&self) -> usize {
        let guard = self.state.lock().expect("uow lock");
        guard.vouchers.len()
    }

    pub fn get_period(&self, company: CompanyId, year: i32, month: u8) -> Option<StoredPeriod> {
        let guard = self.state.lock().expect("uow lock");
        guard.periods.get(&(company, year, month)).cloned()
    }

    pub fn sequence_value(
        &self,
        company: CompanyId,
        voucher_type: &str,
        year: i32,
        month: u8,
    ) -> u32 {
        let guard = self.state.lock().expect("uow lock");
        guard
            .sequences
            .get(&(company, voucher_type.to_owned(), year, month))
            .copied()
            .unwrap_or(0)
    }

    pub fn audit_logs(&self) -> Vec<AuditRecord> {
        let guard = self.state.lock().expect("uow lock");
        guard.audit_logs.clone()
    }

    pub fn set_fail_audit_on(&self, action: Option<&str>) {
        let mut guard = self.state.lock().expect("uow lock");
        guard.fail_audit_on_action = action.map(str::to_owned);
    }
}

struct FakeGlTx {
    state: FakeGlState,
}

impl GlTx for FakeGlTx {
    fn next_voucher_id(&mut self) -> Result<VoucherId, AppError> {
        self.state.next_voucher_seq += 1;
        Ok(voucher_id(0x1000 + self.state.next_voucher_seq))
    }

    fn next_voucher_number(
        &mut self,
        company_id: CompanyId,
        voucher_type: &str,
        year: i32,
        month: u8,
    ) -> Result<String, AppError> {
        let key = (company_id, voucher_type.to_owned(), year, month);
        let next = self.state.sequences.get(&key).copied().unwrap_or(0) + 1;
        self.state.sequences.insert(key, next);
        Ok(format!("{voucher_type}-{year:04}{month:02}-{next:04}"))
    }

    fn record_audit(
        &mut self,
        company_id: Option<CompanyId>,
        actor: UserId,
        action: &str,
        entity_type: &str,
        entity_id: &str,
        details: &str,
    ) -> Result<(), AppError> {
        if self.state.fail_audit_on_action.as_deref() == Some(action) {
            return Err(AppError::Storage(format!(
                "simulated audit failure on {action}"
            )));
        }
        self.state.audit_logs.push(AuditRecord {
            company_id,
            actor,
            action: action.to_owned(),
            entity_type: entity_type.to_owned(),
            entity_id: entity_id.to_owned(),
            details: details.to_owned(),
        });
        Ok(())
    }

    fn get_company_config(
        &self,
        company_id: CompanyId,
    ) -> Result<Option<CompanyGlConfig>, AppError> {
        Ok(self.state.companies.get(&company_id).cloned())
    }

    fn account_exists(&self, company_id: CompanyId, account_code: &str) -> Result<bool, AppError> {
        Ok(self
            .state
            .accounts
            .contains(&(company_id, account_code.to_owned())))
    }

    fn insert_voucher(&mut self, voucher: &StoredVoucher) -> Result<(), AppError> {
        let key = (voucher.company_id, voucher.id);
        if self.state.vouchers.contains_key(&key) {
            return Err(AppError::Conflict("duplicate voucher id".to_owned()));
        }
        self.state.vouchers.insert(key, voucher.clone());
        Ok(())
    }

    fn get_voucher(
        &self,
        company_id: CompanyId,
        voucher_id: VoucherId,
    ) -> Result<Option<StoredVoucher>, AppError> {
        Ok(self.state.vouchers.get(&(company_id, voucher_id)).cloned())
    }

    fn mark_voucher_posted(
        &mut self,
        company_id: CompanyId,
        voucher_id: VoucherId,
        voucher_number: &str,
        checker_id: UserId,
        posted_at: &str,
    ) -> Result<(), AppError> {
        let Some(voucher) = self.state.vouchers.get_mut(&(company_id, voucher_id)) else {
            return Err(AppError::NotFound("voucher not found".to_owned()));
        };
        if !matches!(voucher.status, VoucherStatus::Draft) {
            return Err(AppError::Conflict("voucher is not draft".to_owned()));
        }
        voucher.status = VoucherStatus::Posted {
            voucher_number: voucher_number.to_owned(),
        };
        voucher.checker_id = Some(checker_id);
        voucher.posted_at = Some(posted_at.to_owned());
        Ok(())
    }

    fn mark_voucher_voided(
        &mut self,
        company_id: CompanyId,
        voucher_id: VoucherId,
        voided_by: UserId,
        reason: &str,
        voided_at: &str,
    ) -> Result<(), AppError> {
        let Some(voucher) = self.state.vouchers.get_mut(&(company_id, voucher_id)) else {
            return Err(AppError::NotFound("voucher not found".to_owned()));
        };
        let next_status = match &voucher.status {
            VoucherStatus::Posted { voucher_number } => VoucherStatus::Voided {
                voucher_number: voucher_number.clone(),
                reason: reason.to_owned(),
            },
            VoucherStatus::Draft => {
                return Err(AppError::Conflict("cannot void draft voucher".to_owned()));
            }
            VoucherStatus::Voided { .. } => {
                return Err(AppError::Domain(domain::AccountingError::AlreadyVoided));
            }
        };
        voucher.status = next_status;
        voucher.voided_by = Some(voided_by);
        voucher.voided_at = Some(voided_at.to_owned());
        Ok(())
    }

    fn get_period(
        &self,
        company_id: CompanyId,
        year: i32,
        month: u8,
    ) -> Result<Option<StoredPeriod>, AppError> {
        Ok(self.state.periods.get(&(company_id, year, month)).cloned())
    }

    fn save_period(&mut self, period: &StoredPeriod) -> Result<(), AppError> {
        self.state.periods.insert(
            (period.company_id, period.period.year, period.period.month),
            period.clone(),
        );
        Ok(())
    }
}

impl GlUnitOfWork for FakeGlUow {
    fn execute<T, F>(&self, _company_id: CompanyId, f: F) -> Result<T, AppError>
    where
        F: FnOnce(&mut dyn GlTx) -> Result<T, AppError> + Send + 'static,
        T: Send + 'static,
    {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| AppError::Storage("uow mutex poisoned".to_owned()))?;
        let snapshot = guard.clone();
        let mut tx = FakeGlTx { state: snapshot };
        match f(&mut tx) {
            Ok(val) => {
                *guard = tx.state;
                Ok(val)
            }
            Err(err) => Err(err),
        }
    }
}
