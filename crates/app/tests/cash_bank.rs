use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use app::cash::dto::{
    BankStatementLineInput, BankStatementLineStatus, CreateBankAccountInput, CreateCashDraftInput,
    ImportBankStatementsInput, PostCashVoucherInput, VoidCashVoucherInput,
};
use app::cash::ports::{
    CashTx, CashUnitOfWork, StoredBankAccount, StoredBankStatementLine, StoredCashVoucher,
};
use app::cash::{
    CashService, CashUseCases, create_bank_account, get_cash_balance, import_bank_statements,
    list_bank_accounts,
};
use app::gl::dto::ActorContext;
use app::gl::ports::{CompanyGlConfig, StoredPeriod, StoredVoucher};
use app::{AppError, Clock};
use domain::auth::Role;
use domain::cash::{CashVoucherKind, MatchConfidence};
use domain::gl::VoucherStatus;
use domain::gl::account::AccountingRegime;
use domain::{
    AccountingError, BankAccountId, BankStatementLineId, CashVoucherId, CompanyId, Money, UserId,
    VoucherId,
};

fn test_uuid<U: std::str::FromStr>(n: u128) -> U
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

fn company_id(n: u128) -> CompanyId {
    CompanyId::new(&format!("010123456{n}"))
}

fn user_id(n: u128) -> UserId {
    UserId(test_uuid(n))
}

fn bank_account_id(n: u128) -> BankAccountId {
    BankAccountId(test_uuid(n))
}

fn cash_voucher_id(n: u128) -> CashVoucherId {
    CashVoucherId(test_uuid(n))
}

fn voucher_id(n: u128) -> VoucherId {
    VoucherId(test_uuid(n))
}

fn statement_line_id(n: u128) -> BankStatementLineId {
    BankStatementLineId(test_uuid(n))
}

fn money(raw: &str) -> Money {
    Money::parse_exact(raw).expect("valid test decimal")
}

fn actor(company: CompanyId, user: UserId, role: Role) -> ActorContext {
    ActorContext {
        company_id: company,
        user_id: user,
        role,
    }
}

#[derive(Debug, Clone)]
struct FakeClock {
    current: Arc<Mutex<String>>,
}

impl FakeClock {
    fn new(initial: &str) -> Self {
        Self {
            current: Arc::new(Mutex::new(initial.to_owned())),
        }
    }
}

impl Clock for FakeClock {
    fn now_rfc3339(&self) -> String {
        self.current.lock().expect("clock lock").clone()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AuditRecord {
    company_id: Option<CompanyId>,
    actor: UserId,
    action: String,
    entity_type: String,
    entity_id: String,
    details: String,
}

#[derive(Debug, Clone, Default)]
struct FakeCashState {
    companies: HashMap<CompanyId, CompanyGlConfig>,
    accounts: HashSet<(CompanyId, String)>,
    periods: HashMap<(CompanyId, i32, u8), StoredPeriod>,
    bank_accounts: HashMap<(CompanyId, BankAccountId), StoredBankAccount>,
    cash_vouchers: HashMap<(CompanyId, CashVoucherId), StoredCashVoucher>,
    gl_vouchers: HashMap<(CompanyId, VoucherId), StoredVoucher>,
    statement_lines: HashMap<(CompanyId, BankStatementLineId), StoredBankStatementLine>,
    sequences: HashMap<(CompanyId, String, i32, u8), u32>,
    next_seq: u128,
    audit_logs: Vec<AuditRecord>,
    fail_audit_on_action: Option<String>,
}

#[derive(Debug, Clone, Default)]
struct FakeCashUow {
    state: Arc<Mutex<FakeCashState>>,
}

impl FakeCashUow {
    fn with_seeded_company(company: CompanyId) -> Self {
        let uow = Self::default();
        uow.seed_company(company);
        uow
    }

    fn seed_company(&self, company: CompanyId) {
        let mut guard = self.state.lock().expect("uow lock");
        guard.companies.insert(
            company,
            CompanyGlConfig {
                company_id: company,
                regime: AccountingRegime::Tt99_2025,
                functional_currency: "VND".to_owned(),
                approval_threshold: None,
            },
        );
        for code in [
            "1111", "1121", "1122", "131", "1331", "141", "331", "5111", "642",
        ] {
            guard.accounts.insert((company, code.to_owned()));
        }
    }

    fn statement_line_count(&self) -> usize {
        self.state.lock().expect("uow lock").statement_lines.len()
    }

    fn audit_logs(&self) -> Vec<AuditRecord> {
        self.state.lock().expect("uow lock").audit_logs.clone()
    }

    fn clear_audit_logs(&self) {
        self.state.lock().expect("uow lock").audit_logs.clear();
    }

    fn set_fail_audit_on(&self, action: Option<&str>) {
        self.state.lock().expect("uow lock").fail_audit_on_action = action.map(str::to_owned);
    }
}

struct FakeCashTx {
    state: FakeCashState,
}

impl CashTx for FakeCashTx {
    fn next_bank_account_id(&mut self) -> Result<BankAccountId, AppError> {
        self.state.next_seq += 1;
        Ok(bank_account_id(0x1000 + self.state.next_seq))
    }

    fn next_cash_voucher_id(&mut self) -> Result<CashVoucherId, AppError> {
        self.state.next_seq += 1;
        Ok(cash_voucher_id(0x2000 + self.state.next_seq))
    }

    fn next_gl_voucher_id(&mut self) -> Result<VoucherId, AppError> {
        self.state.next_seq += 1;
        Ok(voucher_id(0x3000 + self.state.next_seq))
    }

    fn next_statement_line_id(&mut self) -> Result<BankStatementLineId, AppError> {
        self.state.next_seq += 1;
        Ok(statement_line_id(0x4000 + self.state.next_seq))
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

    fn get_period(
        &self,
        company_id: CompanyId,
        year: i32,
        month: u8,
    ) -> Result<Option<StoredPeriod>, AppError> {
        Ok(self.state.periods.get(&(company_id, year, month)).cloned())
    }

    fn insert_bank_account(&mut self, account: &StoredBankAccount) -> Result<(), AppError> {
        let dup =
            self.state.bank_accounts.values().any(|b| {
                b.company_id == account.company_id && b.bank_acc_no == account.bank_acc_no
            });
        if dup {
            return Err(AppError::Conflict("duplicate bank_acc_no".to_owned()));
        }
        self.state
            .bank_accounts
            .insert((account.company_id, account.id), account.clone());
        Ok(())
    }

    fn get_bank_account(
        &self,
        company_id: CompanyId,
        bank_account_id: BankAccountId,
    ) -> Result<Option<StoredBankAccount>, AppError> {
        Ok(self
            .state
            .bank_accounts
            .get(&(company_id, bank_account_id))
            .cloned())
    }

    fn list_bank_accounts(
        &self,
        company_id: CompanyId,
    ) -> Result<Vec<StoredBankAccount>, AppError> {
        Ok(self
            .state
            .bank_accounts
            .values()
            .filter(|b| b.company_id == company_id)
            .cloned()
            .collect())
    }

    fn get_gl_account_balance(
        &self,
        company_id: CompanyId,
        account_code: &str,
    ) -> Result<Money, AppError> {
        let mut net = Money::ZERO;
        for v in self.state.gl_vouchers.values() {
            if v.company_id != company_id || !matches!(v.status, VoucherStatus::Posted { .. }) {
                continue;
            }
            for line in &v.lines {
                if line.account_code == account_code {
                    net = net.checked_add(line.debit)?;
                    net = net.checked_sub(line.credit)?;
                }
            }
        }
        Ok(net)
    }

    fn sum_posted_cash_to_supplier_on_date(
        &self,
        company_id: CompanyId,
        supplier_tax_code: &str,
        posting_date: &str,
    ) -> Result<Money, AppError> {
        let mut total = Money::ZERO;
        for v in self.state.cash_vouchers.values() {
            if v.company_id == company_id
                && v.kind == CashVoucherKind::Payment
                && v.payment_method == domain::cash::PaymentMethod::Cash
                && matches!(v.status, VoucherStatus::Posted { .. })
                && v.posting_date == posting_date
                && v.supplier_tax_code.as_deref() == Some(supplier_tax_code)
            {
                total = total.checked_add(v.amount_vnd)?;
            }
        }
        Ok(total)
    }

    fn is_voucher_matched(
        &self,
        company_id: CompanyId,
        cash_voucher_id: CashVoucherId,
    ) -> Result<bool, AppError> {
        Ok(self.state.statement_lines.values().any(|l| {
            l.company_id == company_id
                && l.status == BankStatementLineStatus::Matched
                && l.matched_cash_voucher_id == Some(cash_voucher_id)
        }))
    }

    fn insert_cash_voucher(&mut self, voucher: &StoredCashVoucher) -> Result<(), AppError> {
        self.state
            .cash_vouchers
            .insert((voucher.company_id, voucher.id), voucher.clone());
        Ok(())
    }

    fn get_cash_voucher(
        &self,
        company_id: CompanyId,
        cash_voucher_id: CashVoucherId,
    ) -> Result<Option<StoredCashVoucher>, AppError> {
        Ok(self
            .state
            .cash_vouchers
            .get(&(company_id, cash_voucher_id))
            .cloned())
    }

    fn update_cash_voucher_posted(
        &mut self,
        company_id: CompanyId,
        cash_voucher_id: CashVoucherId,
        gl_voucher_id: VoucherId,
        voucher_number: &str,
        checker_id: UserId,
        posted_at: &str,
        vat_deductible: bool,
        cit_deductible: bool,
        compliance_reason: Option<&str>,
    ) -> Result<(), AppError> {
        let Some(v) = self
            .state
            .cash_vouchers
            .get_mut(&(company_id, cash_voucher_id))
        else {
            return Err(AppError::NotFound("cash voucher not found".to_owned()));
        };
        v.status = VoucherStatus::Posted {
            voucher_number: voucher_number.to_owned(),
        };
        v.gl_voucher_id = Some(gl_voucher_id);
        v.checker_id = Some(checker_id);
        v.posted_at = Some(posted_at.to_owned());
        v.vat_deductible = vat_deductible;
        v.cit_deductible = cit_deductible;
        v.compliance_reason = compliance_reason.map(str::to_owned);
        Ok(())
    }

    fn update_cash_voucher_voided(
        &mut self,
        company_id: CompanyId,
        cash_voucher_id: CashVoucherId,
        voided_by: UserId,
        reason: &str,
        voided_at: &str,
    ) -> Result<(), AppError> {
        let Some(v) = self
            .state
            .cash_vouchers
            .get_mut(&(company_id, cash_voucher_id))
        else {
            return Err(AppError::NotFound("cash voucher not found".to_owned()));
        };
        v.status = v.status.clone().void(reason)?;
        v.voided_by = Some(voided_by);
        v.voided_at = Some(voided_at.to_owned());
        Ok(())
    }

    fn insert_posted_gl_voucher(&mut self, voucher: &StoredVoucher) -> Result<(), AppError> {
        self.state
            .gl_vouchers
            .insert((voucher.company_id, voucher.id), voucher.clone());
        Ok(())
    }

    fn mark_gl_voucher_voided(
        &mut self,
        company_id: CompanyId,
        voucher_id: VoucherId,
        voided_by: UserId,
        reason: &str,
        voided_at: &str,
    ) -> Result<(), AppError> {
        let Some(v) = self.state.gl_vouchers.get_mut(&(company_id, voucher_id)) else {
            return Err(AppError::NotFound("gl voucher not found".to_owned()));
        };
        v.status = v.status.clone().void(reason)?;
        v.voided_by = Some(voided_by);
        v.voided_at = Some(voided_at.to_owned());
        Ok(())
    }

    fn insert_statement_lines(
        &mut self,
        lines: &[StoredBankStatementLine],
    ) -> Result<(), AppError> {
        for line in lines {
            self.state
                .statement_lines
                .insert((line.company_id, line.id), line.clone());
        }
        Ok(())
    }

    fn list_unmatched_statement_lines(
        &self,
        company_id: CompanyId,
        bank_account_id: BankAccountId,
    ) -> Result<Vec<StoredBankStatementLine>, AppError> {
        Ok(self
            .state
            .statement_lines
            .values()
            .filter(|l| {
                l.company_id == company_id
                    && l.bank_account_id == bank_account_id
                    && l.status == BankStatementLineStatus::Unmatched
            })
            .cloned()
            .collect())
    }

    fn list_unmatched_posted_bank_vouchers(
        &self,
        company_id: CompanyId,
        bank_account_id: BankAccountId,
    ) -> Result<Vec<StoredCashVoucher>, AppError> {
        let matched: HashSet<CashVoucherId> = self
            .state
            .statement_lines
            .values()
            .filter_map(|l| {
                if l.company_id == company_id && l.status == BankStatementLineStatus::Matched {
                    l.matched_cash_voucher_id
                } else {
                    None
                }
            })
            .collect();
        Ok(self
            .state
            .cash_vouchers
            .values()
            .filter(|v| {
                v.company_id == company_id
                    && v.bank_account_id == Some(bank_account_id)
                    && matches!(v.status, VoucherStatus::Posted { .. })
                    && !matched.contains(&v.id)
            })
            .cloned()
            .collect())
    }

    fn mark_statement_matched(
        &mut self,
        company_id: CompanyId,
        statement_line_id: BankStatementLineId,
        cash_voucher_id: CashVoucherId,
    ) -> Result<(), AppError> {
        let Some(line) = self
            .state
            .statement_lines
            .get_mut(&(company_id, statement_line_id))
        else {
            return Err(AppError::NotFound("statement line not found".to_owned()));
        };
        line.status = BankStatementLineStatus::Matched;
        line.matched_cash_voucher_id = Some(cash_voucher_id);
        Ok(())
    }
}

impl CashUnitOfWork for FakeCashUow {
    fn execute<T, F>(&self, _company_id: CompanyId, f: F) -> Result<T, AppError>
    where
        F: FnOnce(&mut dyn CashTx) -> Result<T, AppError> + Send + 'static,
        T: Send + 'static,
    {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| AppError::Storage("uow mutex poisoned".to_owned()))?;
        let snapshot = guard.clone();
        let mut tx = FakeCashTx { state: snapshot };
        match f(&mut tx) {
            Ok(val) => {
                *guard = tx.state;
                Ok(val)
            }
            Err(err) => Err(err),
        }
    }
}

fn bank_input(acc_no: &str) -> CreateBankAccountInput {
    CreateBankAccountInput {
        bank_acc_no: acc_no.to_owned(),
        bank_name: "ACB".to_owned(),
        currency_code: "vnd".to_owned(),
        gl_account_code: "1121".to_owned(),
        overdraft_limit: Money::ZERO,
    }
}

#[test]
fn bank_account_crud_rbac_and_validation() {
    let co = company_id(1);
    let client = user_id(10);
    let chief = user_id(20);
    let uow = FakeCashUow::with_seeded_company(co);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-10T01:00:00Z"));

    for role in [
        Role::SystemAdmin,
        Role::JuniorDataEntry,
        Role::FirmOwner,
        Role::Auditor,
    ] {
        let res = create_bank_account(&uow, &clock, actor(co, client, role), bank_input("001"));
        assert!(matches!(res, Err(AppError::Forbidden(_))));
    }

    // Input validation checks
    let mut bad_acc = bank_input("  ");
    assert!(matches!(
        create_bank_account(
            &uow,
            &clock,
            actor(co, client, Role::ClientAccountant),
            bad_acc.clone()
        ),
        Err(AppError::Validation(_))
    ));
    bad_acc.bank_acc_no = "001".to_owned();
    bad_acc.currency_code = "VN".to_owned();
    assert!(matches!(
        create_bank_account(
            &uow,
            &clock,
            actor(co, client, Role::ClientAccountant),
            bad_acc.clone()
        ),
        Err(AppError::Validation(_))
    ));
    bad_acc.currency_code = "VND".to_owned();
    bad_acc.gl_account_code = "9999".to_owned();
    assert!(matches!(
        create_bank_account(
            &uow,
            &clock,
            actor(co, client, Role::ClientAccountant),
            bad_acc.clone()
        ),
        Err(AppError::Validation(_))
    ));
    bad_acc.gl_account_code = "1121".to_owned();
    bad_acc.overdraft_limit = money("-1");
    assert_eq!(
        create_bank_account(
            &uow,
            &clock,
            actor(co, client, Role::ClientAccountant),
            bad_acc
        ),
        Err(AppError::Domain(AccountingError::NegativeAmount))
    );

    let created = create_bank_account(
        &uow,
        &clock,
        actor(co, client, Role::ClientAccountant),
        bank_input(" 123456 "),
    )
    .expect("create bank account");
    assert_eq!(created.bank_acc_no, "123456");
    assert_eq!(created.currency_code, "VND");
    assert!(created.is_active);

    // Duplicate account number -> Conflict
    let dup = create_bank_account(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        bank_input("123456"),
    );
    assert!(matches!(dup, Err(AppError::Conflict(_))));

    // list_bank_accounts RBAC: SystemAdmin blocked, all tenant roles allowed
    assert!(matches!(
        list_bank_accounts(&uow, actor(co, chief, Role::SystemAdmin)),
        Err(AppError::Forbidden(_))
    ));
    for role in [
        Role::FirmOwner,
        Role::Auditor,
        Role::JuniorDataEntry,
        Role::ClientAccountant,
        Role::ChiefAccountant,
    ] {
        let listed = list_bank_accounts(&uow, actor(co, chief, role)).expect("list");
        assert_eq!(listed.len(), 1);
    }

    let logs = uow.audit_logs();
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].action, "CREATE_BANK_ACCOUNT");
}

#[test]
fn get_cash_balance_rbac_validation_and_posted_only() {
    let co = company_id(2);
    let maker = user_id(11);
    let chief = user_id(21);
    let uow = FakeCashUow::with_seeded_company(co);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));
    let svc = CashService::new(uow.clone(), clock);

    assert!(matches!(
        get_cash_balance(&uow, actor(co, chief, Role::SystemAdmin), "1111"),
        Err(AppError::Forbidden(_))
    ));
    assert!(matches!(
        get_cash_balance(&uow, actor(co, chief, Role::Auditor), " "),
        Err(AppError::Validation(_))
    ));
    assert!(matches!(
        get_cash_balance(&uow, actor(co, chief, Role::Auditor), "9999"),
        Err(AppError::Validation(_))
    ));

    // Unposted draft does not change balance
    let draft = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::Receipt,
                bank_account_id: None,
                cash_account_code: "1111".to_owned(),
                counterpart_account_code: "5111".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("7000000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Draft receipt".to_owned(),
                supplier_tax_code: None,
                invoice_ref: None,
            },
        )
        .expect("draft");
    assert_eq!(
        svc.get_cash_balance(actor(co, chief, Role::Auditor), "1111")
            .expect("balance")
            .balance_vnd,
        Money::ZERO
    );

    svc.post_cash_voucher(
        actor(co, chief, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: draft.id,
        },
    )
    .expect("post");
    assert_eq!(
        svc.get_cash_balance(actor(co, chief, Role::Auditor), "1111")
            .expect("balance after post")
            .balance_vnd,
        money("7000000")
    );
}

#[test]
fn import_bank_statements_and_deterministic_auto_matching() {
    let co = company_id(3);
    let maker = user_id(12);
    let chief = user_id(22);
    let uow = FakeCashUow::with_seeded_company(co);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));
    let svc = CashService::new(uow.clone(), clock);

    let bank = svc
        .create_bank_account(
            actor(co, chief, Role::ChiefAccountant),
            bank_input("11210001"),
        )
        .expect("create bank");

    // 1. BC with ref "INV-100" -> Pass 1 ExactWithRef
    let bc_ref = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::CreditAdvice,
                bank_account_id: Some(bank.id),
                cash_account_code: "1121".to_owned(),
                counterpart_account_code: "131".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("20000000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Receipt with ref".to_owned(),
                supplier_tax_code: None,
                invoice_ref: Some("INV-100".to_owned()),
            },
        )
        .expect("bc_ref");
    svc.post_cash_voucher(
        actor(co, chief, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: bc_ref.id,
        },
    )
    .expect("post bc_ref");

    // 2. BN without ref -> Pass 2 ExactAmountAndDate (unambiguous 1-to-1)
    let bn_unique = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::DebitAdvice,
                bank_account_id: Some(bank.id),
                cash_account_code: "1121".to_owned(),
                counterpart_account_code: "331".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("8000000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Unique BN".to_owned(),
                supplier_tax_code: None,
                invoice_ref: None,
            },
        )
        .expect("bn_unique");
    svc.post_cash_voucher(
        actor(co, chief, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: bn_unique.id,
        },
    )
    .expect("post bn_unique");

    // 3. Two identical unreferenced BC vouchers on 2027-07-16 for 5,000,000 -> ambiguous bucket
    for _ in 0..2 {
        let dup_bc = svc
            .create_cash_draft(
                actor(co, maker, Role::JuniorDataEntry),
                CreateCashDraftInput {
                    kind: CashVoucherKind::CreditAdvice,
                    bank_account_id: Some(bank.id),
                    cash_account_code: "1121".to_owned(),
                    counterpart_account_code: "131".to_owned(),
                    currency_code: "VND".to_owned(),
                    orig_amount: money("5000000"),
                    fx_rate: money("1"),
                    posting_date: "2027-07-16".to_owned(),
                    description: "Ambiguous BC".to_owned(),
                    supplier_tax_code: None,
                    invoice_ref: None,
                },
            )
            .expect("dup_bc");
        svc.post_cash_voucher(
            actor(co, chief, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: dup_bc.id,
            },
        )
        .expect("post dup_bc");
    }

    // Unauthorized roles blocked
    for role in [Role::SystemAdmin, Role::FirmOwner, Role::Auditor] {
        let res = svc.import_bank_statements(
            actor(co, maker, role),
            ImportBankStatementsInput {
                bank_account_id: bank.id,
                lines: vec![BankStatementLineInput {
                    tx_date: "2027-07-15".to_owned(),
                    is_credit: true,
                    amount: money("20000000"),
                    description: "line".to_owned(),
                    reference: Some("INV-100".to_owned()),
                }],
            },
        );
        assert!(matches!(res, Err(AppError::Forbidden(_))));
    }

    uow.clear_audit_logs();
    let import = svc
        .import_bank_statements(
            actor(co, maker, Role::JuniorDataEntry),
            ImportBankStatementsInput {
                bank_account_id: bank.id,
                lines: vec![
                    BankStatementLineInput {
                        tx_date: "2027-07-15".to_owned(),
                        is_credit: true,
                        amount: money("20000000"),
                        description: "Transfer INV-100".to_owned(),
                        reference: Some(" INV-100 ".to_owned()),
                    },
                    BankStatementLineInput {
                        tx_date: "2027-07-15".to_owned(),
                        is_credit: false,
                        amount: money("8000000"),
                        description: "Vendor debit".to_owned(),
                        reference: None,
                    },
                    BankStatementLineInput {
                        tx_date: "2027-07-16".to_owned(),
                        is_credit: true,
                        amount: money("5000000"),
                        description: "Dup 1".to_owned(),
                        reference: None,
                    },
                    BankStatementLineInput {
                        tx_date: "2027-07-16".to_owned(),
                        is_credit: true,
                        amount: money("5000000"),
                        description: "Dup 2".to_owned(),
                        reference: None,
                    },
                ],
            },
        )
        .expect("import statements");

    assert_eq!(import.imported_count, 4);
    assert_eq!(import.matched_count, 2);
    assert_eq!(import.lines[0].status, BankStatementLineStatus::Matched);
    assert_eq!(import.lines[0].matched_cash_voucher_id, Some(bc_ref.id));
    assert_eq!(import.lines[1].status, BankStatementLineStatus::Matched);
    assert_eq!(import.lines[1].matched_cash_voucher_id, Some(bn_unique.id));
    assert_eq!(import.lines[2].status, BankStatementLineStatus::Unmatched);
    assert_eq!(import.lines[3].status, BankStatementLineStatus::Unmatched);

    let confidences: HashMap<CashVoucherId, MatchConfidence> = import
        .matches
        .iter()
        .map(|m| (m.cash_voucher_id, m.confidence))
        .collect();
    assert_eq!(
        confidences.get(&bc_ref.id),
        Some(&MatchConfidence::ExactWithRef)
    );
    assert_eq!(
        confidences.get(&bn_unique.id),
        Some(&MatchConfidence::ExactAmountAndDate)
    );

    let logs = uow.audit_logs();
    assert_eq!(logs.len(), 2);
    assert_eq!(logs[0].action, "IMPORT_BANK_STATEMENT");
    assert_eq!(logs[1].action, "MATCH_BANK_STATEMENT");

    // Voiding a newly matched bank voucher is blocked with 409 Conflict
    let void_matched = svc.void_cash_voucher(
        actor(co, chief, Role::ChiefAccountant),
        VoidCashVoucherInput {
            cash_voucher_id: bc_ref.id,
            reason: "cannot void reconciled".to_owned(),
        },
    );
    assert!(matches!(void_matched, Err(AppError::Conflict(_))));

    // Import unmatched line -> only IMPORT_BANK_STATEMENT audit emitted (no MATCH_BANK_STATEMENT)
    uow.clear_audit_logs();
    let unmatched_import = svc
        .import_bank_statements(
            actor(co, maker, Role::JuniorDataEntry),
            ImportBankStatementsInput {
                bank_account_id: bank.id,
                lines: vec![BankStatementLineInput {
                    tx_date: "2027-07-17".to_owned(),
                    is_credit: true,
                    amount: money("123456"),
                    description: "Unmatched interest".to_owned(),
                    reference: None,
                }],
            },
        )
        .expect("unmatched import");
    assert_eq!(unmatched_import.matched_count, 0);
    let logs2 = uow.audit_logs();
    assert_eq!(logs2.len(), 1);
    assert_eq!(logs2[0].action, "IMPORT_BANK_STATEMENT");
}

#[test]
fn import_bank_statements_validation_tenant_isolation_and_rollback() {
    let co_a = company_id(4);
    let co_b = company_id(5);
    let maker = user_id(13);
    let chief = user_id(23);
    let uow = FakeCashUow::with_seeded_company(co_a);
    uow.seed_company(co_b);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));
    let svc: Arc<dyn CashUseCases> = Arc::new(CashService::new(uow.clone(), clock.clone()));

    let bank_a = svc
        .create_bank_account(
            actor(co_a, chief, Role::ChiefAccountant),
            bank_input("ACC-A"),
        )
        .expect("bank_a");

    // Empty lines -> Validation
    assert!(matches!(
        import_bank_statements(
            &uow,
            &clock,
            actor(co_a, maker, Role::JuniorDataEntry),
            ImportBankStatementsInput {
                bank_account_id: bank_a.id,
                lines: vec![],
            },
        ),
        Err(AppError::Validation(_))
    ));

    // Zero amount -> Validation; negative amount -> NegativeAmount; bad date -> Validation
    assert!(matches!(
        import_bank_statements(
            &uow,
            &clock,
            actor(co_a, maker, Role::JuniorDataEntry),
            ImportBankStatementsInput {
                bank_account_id: bank_a.id,
                lines: vec![BankStatementLineInput {
                    tx_date: "2027-07-15".to_owned(),
                    is_credit: true,
                    amount: Money::ZERO,
                    description: "zero".to_owned(),
                    reference: None,
                }],
            },
        ),
        Err(AppError::Validation(_))
    ));
    assert_eq!(
        import_bank_statements(
            &uow,
            &clock,
            actor(co_a, maker, Role::JuniorDataEntry),
            ImportBankStatementsInput {
                bank_account_id: bank_a.id,
                lines: vec![BankStatementLineInput {
                    tx_date: "2027-07-15".to_owned(),
                    is_credit: true,
                    amount: money("-100"),
                    description: "neg".to_owned(),
                    reference: None,
                }],
            },
        ),
        Err(AppError::Domain(AccountingError::NegativeAmount))
    );
    assert!(matches!(
        import_bank_statements(
            &uow,
            &clock,
            actor(co_a, maker, Role::JuniorDataEntry),
            ImportBankStatementsInput {
                bank_account_id: bank_a.id,
                lines: vec![BankStatementLineInput {
                    tx_date: "2027-02-29".to_owned(),
                    is_credit: true,
                    amount: money("100"),
                    description: "bad date".to_owned(),
                    reference: None,
                }],
            },
        ),
        Err(AppError::Validation(_))
    ));

    // Cross-company access to bank_a from co_b -> NotFound
    assert!(matches!(
        svc.import_bank_statements(
            actor(co_b, maker, Role::JuniorDataEntry),
            ImportBankStatementsInput {
                bank_account_id: bank_a.id,
                lines: vec![BankStatementLineInput {
                    tx_date: "2027-07-15".to_owned(),
                    is_credit: true,
                    amount: money("1000"),
                    description: "cross tenant".to_owned(),
                    reference: None,
                }],
            },
        ),
        Err(AppError::NotFound(_))
    ));

    // Audit failure rolls back statement lines completely
    uow.set_fail_audit_on(Some("IMPORT_BANK_STATEMENT"));
    let failed_import = svc.import_bank_statements(
        actor(co_a, maker, Role::JuniorDataEntry),
        ImportBankStatementsInput {
            bank_account_id: bank_a.id,
            lines: vec![BankStatementLineInput {
                tx_date: "2027-07-15".to_owned(),
                is_credit: true,
                amount: money("1000"),
                description: "rollback".to_owned(),
                reference: None,
            }],
        },
    );
    assert!(matches!(failed_import, Err(AppError::Storage(_))));
    assert_eq!(uow.statement_line_count(), 0);
}
