use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use app::cash::dto::{
    BankStatementLineStatus, CashVoucherOutput, CreateCashDraftInput, PostCashVoucherInput,
    VoidCashVoucherInput,
};
use app::cash::ports::{
    CashTx, CashUnitOfWork, StoredBankAccount, StoredBankStatementLine, StoredCashVoucher,
};
use app::cash::{
    CashService, CashUseCases, create_cash_draft, post_cash_voucher, void_cash_voucher,
};
use app::gl::dto::ActorContext;
use app::gl::ports::{CompanyGlConfig, StoredPeriod, StoredVoucher};
use app::{AppError, Clock};
use domain::auth::Role;
use domain::cash::CashVoucherKind;
use domain::gl::VoucherStatus;
use domain::gl::account::AccountingRegime;
use domain::gl::period::AccountingPeriod;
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

    fn set(&self, ts: &str) {
        *self.current.lock().expect("clock lock") = ts.to_owned();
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
    fn with_seeded_company(company: CompanyId, approval_threshold: Option<Money>) -> Self {
        let uow = Self::default();
        let mut guard = uow.state.lock().expect("uow lock");
        guard.companies.insert(
            company,
            CompanyGlConfig {
                company_id: company,
                regime: AccountingRegime::Tt99_2025,
                functional_currency: "VND".to_owned(),
                approval_threshold,
            },
        );
        for code in [
            "1111", "1121", "1122", "131", "1331", "141", "331", "5111", "642",
        ] {
            guard.accounts.insert((company, code.to_owned()));
        }
        drop(guard);
        uow
    }

    fn seed_bank_account(&self, bank: StoredBankAccount) {
        let mut guard = self.state.lock().expect("uow lock");
        guard.bank_accounts.insert((bank.company_id, bank.id), bank);
    }

    fn set_period_closed(&self, company: CompanyId, year: i32, month: u8, closed_by: UserId) {
        let period = AccountingPeriod::open(year, month)
            .expect("open")
            .close()
            .expect("close");
        let mut guard = self.state.lock().expect("uow lock");
        guard.periods.insert(
            (company, year, month),
            StoredPeriod {
                company_id: company,
                period,
                closed_by: Some(closed_by),
                closed_at: Some("2027-07-31T23:59:59Z".to_owned()),
            },
        );
    }

    fn set_period_open(&self, company: CompanyId, year: i32, month: u8) {
        let period = AccountingPeriod::open(year, month).expect("open");
        let mut guard = self.state.lock().expect("uow lock");
        guard.periods.insert(
            (company, year, month),
            StoredPeriod {
                company_id: company,
                period,
                closed_by: None,
                closed_at: None,
            },
        );
    }

    fn mark_voucher_reconciled(
        &self,
        company: CompanyId,
        bank_id: BankAccountId,
        cash_vid: CashVoucherId,
        amount: Money,
        tx_date: &str,
        is_credit: bool,
    ) {
        let mut guard = self.state.lock().expect("uow lock");
        guard.next_seq += 1;
        let line_id = statement_line_id(0x9000 + guard.next_seq);
        guard.statement_lines.insert(
            (company, line_id),
            StoredBankStatementLine {
                id: line_id,
                company_id: company,
                bank_account_id: bank_id,
                tx_date: tx_date.to_owned(),
                is_credit,
                amount,
                description: "Matched bank line".to_owned(),
                reference: None,
                status: BankStatementLineStatus::Matched,
                matched_cash_voucher_id: Some(cash_vid),
                imported_at: "2027-07-16T00:00:00Z".to_owned(),
            },
        );
    }

    fn get_cash_voucher(&self, company: CompanyId, id: CashVoucherId) -> Option<StoredCashVoucher> {
        self.state
            .lock()
            .expect("uow lock")
            .cash_vouchers
            .get(&(company, id))
            .cloned()
    }

    fn get_gl_voucher(&self, company: CompanyId, id: VoucherId) -> Option<StoredVoucher> {
        self.state
            .lock()
            .expect("uow lock")
            .gl_vouchers
            .get(&(company, id))
            .cloned()
    }

    fn cash_voucher_count(&self) -> usize {
        self.state.lock().expect("uow lock").cash_vouchers.len()
    }

    fn gl_voucher_count(&self) -> usize {
        self.state.lock().expect("uow lock").gl_vouchers.len()
    }

    fn sequence_value(&self, company: CompanyId, vtype: &str, year: i32, month: u8) -> u32 {
        self.state
            .lock()
            .expect("uow lock")
            .sequences
            .get(&(company, vtype.to_owned(), year, month))
            .copied()
            .unwrap_or(0)
    }

    fn audit_logs(&self) -> Vec<AuditRecord> {
        self.state.lock().expect("uow lock").audit_logs.clone()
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
        let key = (voucher.company_id, voucher.id);
        if self.state.cash_vouchers.contains_key(&key) {
            return Err(AppError::Conflict("duplicate cash voucher id".to_owned()));
        }
        self.state.cash_vouchers.insert(key, voucher.clone());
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
        if !matches!(v.status, VoucherStatus::Draft) {
            return Err(AppError::Conflict("cash voucher is not draft".to_owned()));
        }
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
        let key = (voucher.company_id, voucher.id);
        if self.state.gl_vouchers.contains_key(&key) {
            return Err(AppError::Conflict("duplicate gl voucher id".to_owned()));
        }
        self.state.gl_vouchers.insert(key, voucher.clone());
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

fn cash_receipt_input(date: &str, amount: &str) -> CreateCashDraftInput {
    CreateCashDraftInput {
        kind: CashVoucherKind::Receipt,
        bank_account_id: None,
        cash_account_code: "1111".to_owned(),
        counterpart_account_code: "5111".to_owned(),
        currency_code: "VND".to_owned(),
        orig_amount: money(amount),
        fx_rate: money("1"),
        posting_date: date.to_owned(),
        description: "Cash sales receipt".to_owned(),
        supplier_tax_code: None,
        invoice_ref: None,
    }
}

fn cash_payment_input(
    date: &str,
    amount: &str,
    supplier_tax_code: Option<&str>,
) -> CreateCashDraftInput {
    CreateCashDraftInput {
        kind: CashVoucherKind::Payment,
        bank_account_id: None,
        cash_account_code: "1111".to_owned(),
        counterpart_account_code: "642".to_owned(),
        currency_code: "VND".to_owned(),
        orig_amount: money(amount),
        fx_rate: money("1"),
        posting_date: date.to_owned(),
        description: "Cash expense payment".to_owned(),
        supplier_tax_code: supplier_tax_code.map(str::to_owned),
        invoice_ref: None,
    }
}

fn seed_active_vnd_bank(uow: &FakeCashUow, company: CompanyId, id: BankAccountId) {
    uow.seed_bank_account(StoredBankAccount {
        id,
        company_id: company,
        bank_acc_no: "0011223344".to_owned(),
        bank_name: "Vietcombank".to_owned(),
        currency_code: "VND".to_owned(),
        gl_account_code: "1121".to_owned(),
        overdraft_limit: money("2000000"),
        is_active: true,
        created_at: "2027-07-01T00:00:00Z".to_owned(),
    });
}

fn post_cash(
    uow: &FakeCashUow,
    clock: &Arc<dyn Clock>,
    ctx: ActorContext,
    id: CashVoucherId,
) -> Result<CashVoucherOutput, AppError> {
    post_cash_voucher(
        uow,
        clock,
        ctx,
        PostCashVoucherInput {
            cash_voucher_id: id,
        },
    )
}

#[test]
fn cash_receipt_and_payment_nominal_lifecycle_create_post_void() {
    let co = company_id(1);
    let junior = user_id(10);
    let chief_post = user_id(20);
    let chief_void = user_id(30);
    let uow = FakeCashUow::with_seeded_company(co, None);
    let clock_impl = Arc::new(FakeClock::new("2027-07-10T01:00:00Z"));
    let clock: Arc<dyn Clock> = clock_impl.clone();

    let pt_draft = create_cash_draft(
        &uow,
        &clock,
        actor(co, junior, Role::JuniorDataEntry),
        cash_receipt_input("2027-07-15", "10000000"),
    )
    .expect("create PT draft");
    assert_eq!(pt_draft.status, VoucherStatus::Draft);
    assert!(pt_draft.vat_deductible);
    assert!(pt_draft.cit_deductible);
    assert_eq!(pt_draft.gl_voucher_id, None);

    clock_impl.set("2027-07-10T02:00:00Z");
    let pt_posted = post_cash(
        &uow,
        &clock,
        actor(co, chief_post, Role::ChiefAccountant),
        pt_draft.id,
    )
    .expect("post PT");
    assert_eq!(
        pt_posted.status,
        VoucherStatus::Posted {
            voucher_number: "PT-202707-0001".to_owned()
        }
    );
    let pt_gl_id = pt_posted.gl_voucher_id.expect("linked GL voucher");
    let pt_gl = uow.get_gl_voucher(co, pt_gl_id).expect("GL voucher stored");
    assert_eq!(pt_gl.lines[0].account_code, "1111");
    assert_eq!(pt_gl.lines[0].debit, money("10000000"));
    assert_eq!(pt_gl.lines[1].account_code, "5111");
    assert_eq!(pt_gl.lines[1].credit, money("10000000"));

    // PC payment of 3M
    let pc_draft = create_cash_draft(
        &uow,
        &clock,
        actor(co, junior, Role::JuniorDataEntry),
        cash_payment_input("2027-07-15", "3000000", Some("0301234567")),
    )
    .expect("create PC draft");
    let pc_posted = post_cash(
        &uow,
        &clock,
        actor(co, chief_post, Role::ChiefAccountant),
        pc_draft.id,
    )
    .expect("post PC");
    assert_eq!(
        pc_posted.status,
        VoucherStatus::Posted {
            voucher_number: "PC-202707-0001".to_owned()
        }
    );
    let pc_gl_id = pc_posted.gl_voucher_id.expect("linked GL voucher");
    let pc_gl = uow.get_gl_voucher(co, pc_gl_id).expect("GL voucher stored");
    assert_eq!(pc_gl.lines[0].account_code, "642");
    assert_eq!(pc_gl.lines[0].debit, money("3000000"));
    assert_eq!(pc_gl.lines[1].account_code, "1111");
    assert_eq!(pc_gl.lines[1].credit, money("3000000"));

    // Balance is now 7,000,000; voiding PC restores 10,000,000 and voids linked GL voucher
    clock_impl.set("2027-07-10T03:00:00Z");
    let pc_voided = void_cash_voucher(
        &uow,
        &clock,
        actor(co, chief_void, Role::ChiefAccountant),
        VoidCashVoucherInput {
            cash_voucher_id: pc_posted.id,
            reason: "  wrong expense account  ".to_owned(),
        },
    )
    .expect("void PC");
    assert_eq!(
        pc_voided.status,
        VoucherStatus::Voided {
            voucher_number: "PC-202707-0001".to_owned(),
            reason: "wrong expense account".to_owned()
        }
    );
    let gl_after_void = uow.get_gl_voucher(co, pc_gl_id).expect("GL voucher kept");
    assert!(matches!(gl_after_void.status, VoucherStatus::Voided { .. }));

    let logs = uow.audit_logs();
    assert_eq!(logs.len(), 5);
    assert_eq!(logs[0].action, "CREATE_CASH_VOUCHER");
    assert_eq!(logs[1].action, "POST_CASH_VOUCHER");
    assert_eq!(logs[4].action, "VOID_CASH_VOUCHER");
}

#[test]
fn rbac_and_sod_enforced_across_cash_voucher_ops() {
    let co = company_id(2);
    let junior = user_id(11);
    let client = user_id(12);
    let chief_a = user_id(21);
    let chief_b = user_id(22);

    // Threshold = None (strict two-step SoD)
    let uow = FakeCashUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    for role in [Role::SystemAdmin, Role::FirmOwner, Role::Auditor] {
        let res = create_cash_draft(
            &uow,
            &clock,
            actor(co, junior, role),
            cash_receipt_input("2027-07-15", "1000000"),
        );
        assert!(matches!(res, Err(AppError::Forbidden(_))));
    }

    let draft = create_cash_draft(
        &uow,
        &clock,
        actor(co, chief_a, Role::ChiefAccountant),
        cash_receipt_input("2027-07-15", "1000000"),
    )
    .expect("chief creates draft");

    for role in [
        Role::SystemAdmin,
        Role::FirmOwner,
        Role::Auditor,
        Role::JuniorDataEntry,
        Role::ClientAccountant,
    ] {
        let res = post_cash(&uow, &clock, actor(co, chief_b, role), draft.id);
        assert!(matches!(res, Err(AppError::Forbidden(_))));
    }

    // Maker == Checker rejected
    let self_post = post_cash(
        &uow,
        &clock,
        actor(co, chief_a, Role::ChiefAccountant),
        draft.id,
    );
    assert!(matches!(self_post, Err(AppError::Forbidden(_))));

    // Different ChiefAccountant succeeds
    let posted = post_cash(
        &uow,
        &clock,
        actor(co, chief_b, Role::ChiefAccountant),
        draft.id,
    )
    .expect("other chief posts");

    for role in [
        Role::SystemAdmin,
        Role::FirmOwner,
        Role::Auditor,
        Role::JuniorDataEntry,
        Role::ClientAccountant,
    ] {
        let res = void_cash_voucher(
            &uow,
            &clock,
            actor(co, chief_b, role),
            VoidCashVoucherInput {
                cash_voucher_id: posted.id,
                reason: "forbidden".to_owned(),
            },
        );
        assert!(matches!(res, Err(AppError::Forbidden(_))));
    }

    // Maker cannot self-void even as ChiefAccountant
    let self_void = void_cash_voucher(
        &uow,
        &clock,
        actor(co, chief_a, Role::ChiefAccountant),
        VoidCashVoucherInput {
            cash_voucher_id: posted.id,
            reason: "self void".to_owned(),
        },
    );
    assert!(matches!(self_void, Err(AppError::Forbidden(_))));

    // Option B threshold = 50,000,000 -> ClientAccountant can self-post < 50M, blocked >= 50M
    let co_b = company_id(3);
    let uow_b = FakeCashUow::with_seeded_company(co_b, Some(money("50000000")));
    let below = create_cash_draft(
        &uow_b,
        &clock,
        actor(co_b, client, Role::ClientAccountant),
        cash_receipt_input("2027-07-15", "4000000"),
    )
    .expect("below draft");
    let below_posted = post_cash(
        &uow_b,
        &clock,
        actor(co_b, client, Role::ClientAccountant),
        below.id,
    )
    .expect("client self-post below threshold");
    assert_eq!(below_posted.checker_id, Some(client));

    let at_thresh = create_cash_draft(
        &uow_b,
        &clock,
        actor(co_b, client, Role::ClientAccountant),
        cash_receipt_input("2027-07-15", "50000000"),
    )
    .expect("at threshold draft");
    let client_at = post_cash(
        &uow_b,
        &clock,
        actor(co_b, client, Role::ClientAccountant),
        at_thresh.id,
    );
    assert!(matches!(client_at, Err(AppError::Forbidden(_))));
}

#[test]
fn period_lock_blocks_post_and_void_with_period_closed() {
    let co = company_id(4);
    let maker = user_id(14);
    let chief = user_id(24);
    let uow = FakeCashUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    uow.set_period_closed(co, 2027, 7, chief);
    let draft = create_cash_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        cash_receipt_input("2027-07-15", "2000000"),
    )
    .expect("draft in closed period succeeds");

    let post_closed = post_cash(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        draft.id,
    );
    assert_eq!(
        post_closed,
        Err(AppError::Domain(AccountingError::PeriodClosed(
            "2027-07".to_owned()
        )))
    );
    assert_eq!(uow.sequence_value(co, "PT", 2027, 7), 0);
    assert_eq!(uow.gl_voucher_count(), 0);

    // Reopen period -> post succeeds; close again -> void blocked
    uow.set_period_open(co, 2027, 7);
    post_cash(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        draft.id,
    )
    .expect("post succeeds after reopen");
    uow.set_period_closed(co, 2027, 7, chief);

    let void_closed = void_cash_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        VoidCashVoucherInput {
            cash_voucher_id: draft.id,
            reason: "void in closed period".to_owned(),
        },
    );
    assert_eq!(
        void_closed,
        Err(AppError::Domain(AccountingError::PeriodClosed(
            "2027-07".to_owned()
        )))
    );
}

#[test]
fn negative_cash_balance_rejected_and_overdraft_respected() {
    let co = company_id(5);
    let maker = user_id(15);
    let chief = user_id(25);
    let bank_id = bank_account_id(1);
    let uow = FakeCashUow::with_seeded_company(co, None);
    seed_active_vnd_bank(&uow, co, bank_id);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));
    let svc = CashService::new(uow.clone(), clock.clone());

    // Seed 1111 = 3,000,000 VND
    let pt = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            cash_receipt_input("2027-07-15", "3000000"),
        )
        .expect("pt");
    svc.post_cash_voucher(
        actor(co, chief, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: pt.id,
        },
    )
    .expect("post pt");

    // Attempt PC = 3,500,000 -> NegativeCashBalance("1111") + complete rollback
    let pc_over = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            cash_payment_input("2027-07-15", "3500000", None),
        )
        .expect("pc_over draft");
    let over_res = svc.post_cash_voucher(
        actor(co, chief, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: pc_over.id,
        },
    );
    assert_eq!(
        over_res,
        Err(AppError::Domain(AccountingError::NegativeCashBalance(
            "1111".to_owned()
        )))
    );
    assert_eq!(uow.sequence_value(co, "PC", 2027, 7), 0);
    assert_eq!(uow.gl_voucher_count(), 1);
    assert_eq!(
        uow.get_cash_voucher(co, pc_over.id).expect("draft").status,
        VoucherStatus::Draft
    );

    // Exact 3,000,000 PC succeeds -> balance 0
    let pc_exact = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            cash_payment_input("2027-07-15", "3000000", None),
        )
        .expect("pc_exact draft");
    svc.post_cash_voucher(
        actor(co, chief, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: pc_exact.id,
        },
    )
    .expect("exact balance post succeeds");
    assert_eq!(
        svc.get_cash_balance(actor(co, chief, Role::ChiefAccountant), "1111")
            .expect("balance")
            .balance_vnd,
        Money::ZERO
    );

    // Bank 1121: seed 1,000,000 via BC, overdraft_limit = 2,000,000
    let bc = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::CreditAdvice,
                bank_account_id: Some(bank_id),
                cash_account_code: "1121".to_owned(),
                counterpart_account_code: "131".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("1000000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Customer transfer".to_owned(),
                supplier_tax_code: None,
                invoice_ref: Some("INV-001".to_owned()),
            },
        )
        .expect("bc");
    svc.post_cash_voucher(
        actor(co, chief, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: bc.id,
        },
    )
    .expect("post bc");

    // BN = 2,500,000 allowed (1M + 2M limit >= 2.5M) -> balance -1,500,000
    let bn_ok = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::DebitAdvice,
                bank_account_id: Some(bank_id),
                cash_account_code: "1121".to_owned(),
                counterpart_account_code: "331".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("2500000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Pay supplier via bank".to_owned(),
                supplier_tax_code: Some("0301234567".to_owned()),
                invoice_ref: Some("BILL-01".to_owned()),
            },
        )
        .expect("bn_ok");
    svc.post_cash_voucher(
        actor(co, chief, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: bn_ok.id,
        },
    )
    .expect("bn within overdraft succeeds");
    assert_eq!(
        svc.get_cash_balance(actor(co, chief, Role::ChiefAccountant), "1121")
            .expect("bank balance")
            .balance_vnd,
        money("-1500000")
    );

    // Next BN = 600,000 exceeds remaining 500,000 overdraft -> NegativeCashBalance("1121")
    let bn_over = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::DebitAdvice,
                bank_account_id: Some(bank_id),
                cash_account_code: "1121".to_owned(),
                counterpart_account_code: "331".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("600000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Exceeds overdraft".to_owned(),
                supplier_tax_code: None,
                invoice_ref: None,
            },
        )
        .expect("bn_over");
    let bn_over_res = svc.post_cash_voucher(
        actor(co, chief, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: bn_over.id,
        },
    );
    assert_eq!(
        bn_over_res,
        Err(AppError::Domain(AccountingError::NegativeCashBalance(
            "1121".to_owned()
        )))
    );
}

#[test]
fn non_cash_5m_vnd_single_daily_aggregate_and_inflow_exemption() {
    let co = company_id(6);
    let maker = user_id(16);
    let chief = user_id(26);
    let bank_id = bank_account_id(2);
    let uow = FakeCashUow::with_seeded_company(co, None);
    seed_active_vnd_bank(&uow, co, bank_id);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));
    let svc: Arc<dyn CashUseCases> = Arc::new(CashService::new(uow, clock));

    // Seed plenty of cash (50M) and bank balance (50M)
    let pt_seed = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            cash_receipt_input("2027-07-15", "50000000"),
        )
        .expect("pt_seed");
    let pt_posted = svc
        .post_cash_voucher(
            actor(co, chief, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: pt_seed.id,
            },
        )
        .expect("post pt_seed");
    // Inflow >= 5M is exempt from non-cash expense restriction
    assert!(pt_posted.vat_deductible);
    assert!(pt_posted.cit_deductible);
    assert_eq!(pt_posted.compliance_reason, None);

    let bc_seed = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::CreditAdvice,
                bank_account_id: Some(bank_id),
                cash_account_code: "1121".to_owned(),
                counterpart_account_code: "131".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("50000000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Bank inflow 50M".to_owned(),
                supplier_tax_code: None,
                invoice_ref: None,
            },
        )
        .expect("bc");
    let bc_posted = svc
        .post_cash_voucher(
            actor(co, chief, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: bc_seed.id,
            },
        )
        .expect("post bc");
    assert!(bc_posted.vat_deductible);
    assert!(bc_posted.cit_deductible);

    // Bank outflow >= 5M is compliant
    let bn = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::DebitAdvice,
                bank_account_id: Some(bank_id),
                cash_account_code: "1121".to_owned(),
                counterpart_account_code: "331".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("15000000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Bank payment 15M".to_owned(),
                supplier_tax_code: Some("0301234567".to_owned()),
                invoice_ref: None,
            },
        )
        .expect("bn");
    let bn_posted = svc
        .post_cash_voucher(
            actor(co, chief, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: bn.id,
            },
        )
        .expect("post bn");
    assert!(bn_posted.vat_deductible);
    assert!(bn_posted.cit_deductible);
    assert_eq!(bn_posted.compliance_reason, None);

    // Single PC 4,999,999 VND -> compliant
    let pc_below = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            cash_payment_input("2027-07-15", "4999999", None),
        )
        .expect("pc_below");
    let pc_below_posted = svc
        .post_cash_voucher(
            actor(co, chief, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: pc_below.id,
            },
        )
        .expect("post pc_below");
    assert!(pc_below_posted.vat_deductible);
    assert!(pc_below_posted.cit_deductible);
    assert_eq!(pc_below_posted.compliance_reason, None);

    // Single PC 5,000,000 VND -> non-deductible
    let pc_5m = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            cash_payment_input("2027-07-15", "5000000", None),
        )
        .expect("pc_5m");
    assert!(!pc_5m.vat_deductible);
    assert!(!pc_5m.cit_deductible);
    assert_eq!(
        pc_5m.compliance_reason.as_deref(),
        Some("CASH_SINGLE_GE_5M_VND")
    );
    let pc_5m_posted = svc
        .post_cash_voucher(
            actor(co, chief, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: pc_5m.id,
            },
        )
        .expect("post pc_5m");
    assert!(!pc_5m_posted.vat_deductible);
    assert!(!pc_5m_posted.cit_deductible);
    assert_eq!(
        pc_5m_posted.compliance_reason.as_deref(),
        Some("CASH_SINGLE_GE_5M_VND")
    );

    // Same-day same-supplier aggregation: two 2,500,000 VND drafts created before either posts
    let pc_agg1 = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            cash_payment_input("2027-07-15", "2500000", Some("0301234567")),
        )
        .expect("pc_agg1");
    let pc_agg2 = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            cash_payment_input("2027-07-15", "2500000", Some("0301234567")),
        )
        .expect("pc_agg2");
    assert!(pc_agg1.vat_deductible);
    assert!(pc_agg2.vat_deductible);

    let p1 = svc
        .post_cash_voucher(
            actor(co, chief, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: pc_agg1.id,
            },
        )
        .expect("post agg1");
    assert!(p1.vat_deductible);
    assert!(p1.cit_deductible);

    let p2 = svc
        .post_cash_voucher(
            actor(co, chief, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: pc_agg2.id,
            },
        )
        .expect("post agg2");
    assert!(!p2.vat_deductible);
    assert!(!p2.cit_deductible);
    assert_eq!(
        p2.compliance_reason.as_deref(),
        Some("CASH_DAILY_AGGREGATE_GE_5M_VND")
    );

    // Different day (2027-07-16) for same supplier starts fresh -> compliant
    let pc_next_day = svc
        .create_cash_draft(
            actor(co, maker, Role::JuniorDataEntry),
            cash_payment_input("2027-07-16", "2500000", Some("0301234567")),
        )
        .expect("pc_next_day");
    let p_next = svc
        .post_cash_voucher(
            actor(co, chief, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: pc_next_day.id,
            },
        )
        .expect("post next day");
    assert!(p_next.vat_deductible);
    assert!(p_next.cit_deductible);
}

#[test]
fn bank_account_checks_and_reconciled_void_conflict() {
    let co = company_id(7);
    let maker = user_id(17);
    let chief = user_id(27);
    let active_bank = bank_account_id(10);
    let inactive_bank = bank_account_id(11);
    let usd_bank = bank_account_id(12);
    let uow = FakeCashUow::with_seeded_company(co, None);
    seed_active_vnd_bank(&uow, co, active_bank);
    uow.seed_bank_account(StoredBankAccount {
        id: inactive_bank,
        company_id: co,
        bank_acc_no: "999999".to_owned(),
        bank_name: "Closed Bank".to_owned(),
        currency_code: "VND".to_owned(),
        gl_account_code: "1121".to_owned(),
        overdraft_limit: Money::ZERO,
        is_active: false,
        created_at: "2027-07-01T00:00:00Z".to_owned(),
    });
    uow.seed_bank_account(StoredBankAccount {
        id: usd_bank,
        company_id: co,
        bank_acc_no: "888888".to_owned(),
        bank_name: "USD Bank".to_owned(),
        currency_code: "USD".to_owned(),
        gl_account_code: "1122".to_owned(),
        overdraft_limit: Money::ZERO,
        is_active: true,
        created_at: "2027-07-01T00:00:00Z".to_owned(),
    });
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    // BC without bank_account_id -> Validation
    let missing_bank = create_cash_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        CreateCashDraftInput {
            kind: CashVoucherKind::CreditAdvice,
            bank_account_id: None,
            cash_account_code: "1121".to_owned(),
            counterpart_account_code: "131".to_owned(),
            currency_code: "VND".to_owned(),
            orig_amount: money("1000000"),
            fx_rate: money("1"),
            posting_date: "2027-07-15".to_owned(),
            description: "Missing bank".to_owned(),
            supplier_tax_code: None,
            invoice_ref: None,
        },
    );
    assert!(matches!(missing_bank, Err(AppError::Validation(_))));

    // PT with bank_account_id -> Validation
    let cash_with_bank = create_cash_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        CreateCashDraftInput {
            kind: CashVoucherKind::Receipt,
            bank_account_id: Some(active_bank),
            cash_account_code: "1111".to_owned(),
            counterpart_account_code: "5111".to_owned(),
            currency_code: "VND".to_owned(),
            orig_amount: money("1000000"),
            fx_rate: money("1"),
            posting_date: "2027-07-15".to_owned(),
            description: "Cash with bank_id".to_owned(),
            supplier_tax_code: None,
            invoice_ref: None,
        },
    );
    assert!(matches!(cash_with_bank, Err(AppError::Validation(_))));

    // Inactive bank -> Conflict
    let inactive_res = create_cash_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        CreateCashDraftInput {
            kind: CashVoucherKind::CreditAdvice,
            bank_account_id: Some(inactive_bank),
            cash_account_code: "1121".to_owned(),
            counterpart_account_code: "131".to_owned(),
            currency_code: "VND".to_owned(),
            orig_amount: money("1000000"),
            fx_rate: money("1"),
            posting_date: "2027-07-15".to_owned(),
            description: "Inactive bank".to_owned(),
            supplier_tax_code: None,
            invoice_ref: None,
        },
    );
    assert!(matches!(inactive_res, Err(AppError::Conflict(_))));

    // Currency mismatch (VND voucher on USD bank) -> Validation
    let ccy_mismatch = create_cash_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        CreateCashDraftInput {
            kind: CashVoucherKind::CreditAdvice,
            bank_account_id: Some(usd_bank),
            cash_account_code: "1122".to_owned(),
            counterpart_account_code: "131".to_owned(),
            currency_code: "VND".to_owned(),
            orig_amount: money("1000000"),
            fx_rate: money("1"),
            posting_date: "2027-07-15".to_owned(),
            description: "Currency mismatch".to_owned(),
            supplier_tax_code: None,
            invoice_ref: None,
        },
    );
    assert!(matches!(ccy_mismatch, Err(AppError::Validation(_))));

    // GL account mismatch (1121 voucher on USD bank 1122) -> Validation
    let gl_mismatch = create_cash_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        CreateCashDraftInput {
            kind: CashVoucherKind::CreditAdvice,
            bank_account_id: Some(usd_bank),
            cash_account_code: "1121".to_owned(),
            counterpart_account_code: "131".to_owned(),
            currency_code: "USD".to_owned(),
            orig_amount: money("100"),
            fx_rate: money("25000"),
            posting_date: "2027-07-15".to_owned(),
            description: "GL account mismatch".to_owned(),
            supplier_tax_code: None,
            invoice_ref: None,
        },
    );
    assert!(matches!(gl_mismatch, Err(AppError::Validation(_))));

    // Reconciled bank voucher cannot be voided -> 409 Conflict
    let bc = create_cash_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        CreateCashDraftInput {
            kind: CashVoucherKind::CreditAdvice,
            bank_account_id: Some(active_bank),
            cash_account_code: "1121".to_owned(),
            counterpart_account_code: "131".to_owned(),
            currency_code: "VND".to_owned(),
            orig_amount: money("5000000"),
            fx_rate: money("1"),
            posting_date: "2027-07-15".to_owned(),
            description: "Reconciled BC".to_owned(),
            supplier_tax_code: None,
            invoice_ref: Some("REF-99".to_owned()),
        },
    )
    .expect("bc");
    let bc_posted =
        post_cash(&uow, &clock, actor(co, chief, Role::ChiefAccountant), bc.id).expect("post bc");
    uow.mark_voucher_reconciled(
        co,
        active_bank,
        bc_posted.id,
        money("5000000"),
        "2027-07-15",
        true,
    );

    let void_matched = void_cash_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        VoidCashVoucherInput {
            cash_voucher_id: bc_posted.id,
            reason: "attempt void matched".to_owned(),
        },
    );
    assert!(matches!(void_matched, Err(AppError::Conflict(_))));
    assert!(matches!(
        uow.get_cash_voucher(co, bc_posted.id).expect("kept").status,
        VoucherStatus::Posted { .. }
    ));
}

#[test]
fn audit_failure_rolls_back_cash_voucher_mutations_atomically() {
    let co = company_id(8);
    let maker = user_id(18);
    let chief = user_id(28);
    let uow = FakeCashUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    uow.set_fail_audit_on(Some("CREATE_CASH_VOUCHER"));
    let failed_create = create_cash_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        cash_receipt_input("2027-07-15", "2000000"),
    );
    assert!(matches!(failed_create, Err(AppError::Storage(_))));
    assert_eq!(uow.cash_voucher_count(), 0);
    assert!(uow.audit_logs().is_empty());

    uow.set_fail_audit_on(None);
    let draft = create_cash_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        cash_receipt_input("2027-07-15", "2000000"),
    )
    .expect("draft");

    uow.set_fail_audit_on(Some("POST_CASH_VOUCHER"));
    let failed_post = post_cash(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        draft.id,
    );
    assert!(matches!(failed_post, Err(AppError::Storage(_))));
    assert_eq!(uow.sequence_value(co, "PT", 2027, 7), 0);
    assert_eq!(uow.gl_voucher_count(), 0);
    assert_eq!(
        uow.get_cash_voucher(co, draft.id).expect("draft").status,
        VoucherStatus::Draft
    );

    uow.set_fail_audit_on(None);
    let posted = post_cash(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        draft.id,
    )
    .expect("retry post succeeds with seq 0001");
    assert_eq!(
        posted.status,
        VoucherStatus::Posted {
            voucher_number: "PT-202707-0001".to_owned()
        }
    );

    uow.set_fail_audit_on(Some("VOID_CASH_VOUCHER"));
    let failed_void = void_cash_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        VoidCashVoucherInput {
            cash_voucher_id: posted.id,
            reason: "rollback void".to_owned(),
        },
    );
    assert!(matches!(failed_void, Err(AppError::Storage(_))));
    assert!(matches!(
        uow.get_cash_voucher(co, posted.id)
            .expect("still posted")
            .status,
        VoucherStatus::Posted { .. }
    ));
    let gl_id = posted.gl_voucher_id.expect("gl id");
    assert!(matches!(
        uow.get_gl_voucher(co, gl_id)
            .expect("gl still posted")
            .status,
        VoucherStatus::Posted { .. }
    ));
}
