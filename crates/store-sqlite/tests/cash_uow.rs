use std::sync::Arc;

use app::cash::dto::{
    BankStatementLineInput, CreateBankAccountInput, CreateCashDraftInput,
    ImportBankStatementsInput, PostCashVoucherInput, VoidCashVoucherInput,
};
use app::cash::{CashService, CashUseCases};
use app::error::AppError;
use app::gl::dto::{
    ActorContext, ClosePeriodInput, CreateDraftInput, CreateDraftLineInput, PostVoucherInput,
};
use app::gl::{GlService, GlUseCases};
use app::ports::Clock;
use domain::auth::Role;
use domain::cash::CashVoucherKind;
use domain::gl::VoucherStatus;
use domain::gl::account::AccountingRegime;
use domain::{AccountingError, CompanyId, Money, UserId};
use rusqlite::Error as SqliteError;
use store_sqlite::StoreError;
use store_sqlite::cash::SqliteCashUnitOfWork;
use store_sqlite::connection::SqliteConfig;
use store_sqlite::gl::{SqliteGlUnitOfWork, default_coa_seed, seed_company_gl};
use store_sqlite::pool::ClientPool;
use tempfile::tempdir;
use uuid::Uuid;

struct FixedClock(&'static str);

impl Clock for FixedClock {
    fn now_rfc3339(&self) -> String {
        self.0.to_owned()
    }
}

fn money(raw: &str) -> Money {
    Money::parse_exact(raw).expect("valid test decimal")
}

fn actor(company_id: CompanyId, user_id: UserId, role: Role) -> ActorContext {
    ActorContext {
        company_id,
        user_id,
        role,
    }
}

#[test]
fn coa_seeds_include_1331_and_141_for_tt99_and_tt133() {
    for regime in [AccountingRegime::Tt99_2025, AccountingRegime::Tt133_2016] {
        let seed = default_coa_seed(regime);
        assert!(seed.iter().any(|(code, _, _)| *code == "1331"));
        assert!(seed.iter().any(|(code, _, _)| *code == "141"));
        assert!(seed.iter().any(|(code, _, _)| *code == "1111"));
        assert!(seed.iter().any(|(code, _, _)| *code == "1121"));
    }
}

#[test]
fn sqlite_cash_and_gl_uow_preserve_domain_errors_and_roll_back() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::from_u128(0xC001));
    let maker = UserId(Uuid::from_u128(0xA001));
    let chief = UserId(Uuid::from_u128(0xA002));
    let clock: Arc<dyn Clock> = Arc::new(FixedClock("2027-07-15T10:00:00Z"));

    seed_company_gl(
        &pool,
        cid,
        AccountingRegime::Tt99_2025,
        "VND",
        None,
        default_coa_seed(AccountingRegime::Tt99_2025),
    )
    .expect("seed gl");

    let cash_svc = CashService::new(
        SqliteCashUnitOfWork::new(Arc::clone(&pool), Arc::clone(&clock)),
        Arc::clone(&clock),
    );
    let gl_svc = GlService::new(
        SqliteGlUnitOfWork::new(Arc::clone(&pool), Arc::clone(&clock)),
        Arc::clone(&clock),
    );

    // Seed 3,000,000 VND cash balance via posted PT.
    let pt = cash_svc
        .create_cash_draft(
            actor(cid, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::Receipt,
                bank_account_id: None,
                cash_account_code: "1111".to_owned(),
                counterpart_account_code: "5111".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("3000000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Cash sales".to_owned(),
                supplier_tax_code: None,
                invoice_ref: None,
            },
        )
        .expect("create PT");
    cash_svc
        .post_cash_voucher(
            actor(cid, chief, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: pt.id,
            },
        )
        .expect("post PT");

    // Attempt PC for 3,500,000 VND -> must fail with NegativeCashBalance("1111") and roll back cleanly.
    let pc = cash_svc
        .create_cash_draft(
            actor(cid, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::Payment,
                bank_account_id: None,
                cash_account_code: "1111".to_owned(),
                counterpart_account_code: "642".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("3500000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Overspend cash".to_owned(),
                supplier_tax_code: None,
                invoice_ref: None,
            },
        )
        .expect("create PC");
    let post_err = cash_svc.post_cash_voucher(
        actor(cid, chief, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: pc.id,
        },
    );
    assert_eq!(
        post_err,
        Err(AppError::Domain(AccountingError::NegativeCashBalance(
            "1111".to_owned()
        )))
    );

    let reader = pool.reader(&cid.0.to_string()).expect("reader");
    {
        let conn = reader.lock().expect("lock");
        let pc_status: String = conn
            .query_row(
                "SELECT status FROM cash_vouchers WHERE id = ?1",
                [pc.id.0.to_string()],
                |r| r.get(0),
            )
            .expect("pc status");
        assert_eq!(pc_status, "DRAFT");

        let gl_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM vouchers", [], |r| r.get(0))
            .expect("gl count");
        assert_eq!(gl_count, 1);

        let pc_seq_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM voucher_sequences WHERE voucher_type = 'PC'",
                [],
                |r| r.get(0),
            )
            .expect("pc seq count");
        assert_eq!(pc_seq_count, 0);

        let post_cash_audits: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM audit_logs WHERE action = 'POST_CASH_VOUCHER'",
                [],
                |r| r.get(0),
            )
            .expect("audit count");
        assert_eq!(post_cash_audits, 1);
    }

    // Also verify SqliteGlUnitOfWork preserves Domain(PeriodClosed) instead of wrapping in Storage!
    let gl_draft = gl_svc
        .create_draft(
            actor(cid, maker, Role::ClientAccountant),
            CreateDraftInput {
                voucher_type: "PKT".to_owned(),
                posting_date: "2027-07-16".to_owned(),
                description: "Closed period".to_owned(),
                intercompany: false,
                lines: vec![
                    CreateDraftLineInput::vnd_debit("1111", money("100000")).expect("debit"),
                    CreateDraftLineInput::vnd_credit("5111", money("100000")).expect("credit"),
                ],
            },
        )
        .expect("create gl draft");
    gl_svc
        .close_period(
            actor(cid, chief, Role::ChiefAccountant),
            ClosePeriodInput {
                year: 2027,
                month: 7,
            },
        )
        .expect("close period");
    let closed_err = gl_svc.post_voucher(
        actor(cid, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: gl_draft.id,
        },
    );
    assert!(matches!(
        closed_err,
        Err(AppError::Domain(AccountingError::PeriodClosed(_)))
    ));
}

#[test]
fn sqlite_cash_uow_persists_5m_compliance_atomic_gl_and_void_immutability() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::from_u128(0xC002));
    let maker = UserId(Uuid::from_u128(0xA011));
    let checker = UserId(Uuid::from_u128(0xA012));
    let voider = UserId(Uuid::from_u128(0xA013));
    let clock: Arc<dyn Clock> = Arc::new(FixedClock("2027-07-15T10:00:00Z"));

    seed_company_gl(
        &pool,
        cid,
        AccountingRegime::Tt99_2025,
        "VND",
        None,
        default_coa_seed(AccountingRegime::Tt99_2025),
    )
    .expect("seed gl");

    let svc = CashService::new(
        SqliteCashUnitOfWork::new(Arc::clone(&pool), Arc::clone(&clock)),
        Arc::clone(&clock),
    );

    // Seed 20,000,000 VND.
    let pt = svc
        .create_cash_draft(
            actor(cid, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::Receipt,
                bank_account_id: None,
                cash_account_code: "1111".to_owned(),
                counterpart_account_code: "5111".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("20000000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Cash inflow".to_owned(),
                supplier_tax_code: None,
                invoice_ref: None,
            },
        )
        .expect("create PT");
    svc.post_cash_voucher(
        actor(cid, checker, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: pt.id,
        },
    )
    .expect("post PT");

    // PC #1: 2,500,000 to MST 0301234567 -> compliant
    let pc1 = svc
        .create_cash_draft(
            actor(cid, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::Payment,
                bank_account_id: None,
                cash_account_code: "1111".to_owned(),
                counterpart_account_code: "141".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("2500000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Supplier cash 1".to_owned(),
                supplier_tax_code: Some(" 0301234567 ".to_owned()),
                invoice_ref: None,
            },
        )
        .expect("create pc1");
    let pc1_posted = svc
        .post_cash_voucher(
            actor(cid, checker, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: pc1.id,
            },
        )
        .expect("post pc1");
    assert!(pc1_posted.vat_deductible);
    assert!(pc1_posted.cit_deductible);
    assert_eq!(pc1_posted.compliance_reason, None);

    // PC #2: 2,500,000 same day + same MST -> aggregate 5,000,000 >= 5M -> disallowed!
    let pc2 = svc
        .create_cash_draft(
            actor(cid, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::Payment,
                bank_account_id: None,
                cash_account_code: "1111".to_owned(),
                counterpart_account_code: "642".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("2500000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Supplier cash 2".to_owned(),
                supplier_tax_code: Some("0301234567".to_owned()),
                invoice_ref: None,
            },
        )
        .expect("create pc2");
    let pc2_posted = svc
        .post_cash_voucher(
            actor(cid, checker, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: pc2.id,
            },
        )
        .expect("post pc2");
    assert!(!pc2_posted.vat_deductible);
    assert!(!pc2_posted.cit_deductible);
    assert_eq!(
        pc2_posted.compliance_reason.as_deref(),
        Some("CASH_DAILY_AGGREGATE_GE_5M_VND")
    );

    // PC #3: single 5,000,000 -> CASH_SINGLE_GE_5M_VND
    let pc3 = svc
        .create_cash_draft(
            actor(cid, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::Payment,
                bank_account_id: None,
                cash_account_code: "1111".to_owned(),
                counterpart_account_code: "1331".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("5000000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Single 5M cash".to_owned(),
                supplier_tax_code: None,
                invoice_ref: None,
            },
        )
        .expect("create pc3");
    let pc3_posted = svc
        .post_cash_voucher(
            actor(cid, checker, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: pc3.id,
            },
        )
        .expect("post pc3");
    assert!(!pc3_posted.vat_deductible);
    assert!(!pc3_posted.cit_deductible);
    assert_eq!(
        pc3_posted.compliance_reason.as_deref(),
        Some("CASH_SINGLE_GE_5M_VND")
    );

    assert_eq!(
        svc.get_cash_balance(actor(cid, checker, Role::Auditor), "1111")
            .expect("bal")
            .balance_vnd,
        money("10000000")
    );

    // Void PC #3 -> atomically voids both cash_vouchers and linked GL vouchers row.
    let pc3_voided = svc
        .void_cash_voucher(
            actor(cid, voider, Role::ChiefAccountant),
            VoidCashVoucherInput {
                cash_voucher_id: pc3.id,
                reason: "Reversed single 5M cash".to_owned(),
            },
        )
        .expect("void pc3");
    assert!(matches!(pc3_voided.status, VoucherStatus::Voided { .. }));

    assert_eq!(
        svc.get_cash_balance(actor(cid, checker, Role::Auditor), "1111")
            .expect("bal after void")
            .balance_vnd,
        money("15000000")
    );

    let reader = pool.reader(&cid.0.to_string()).expect("reader");
    {
        let conn = reader.lock().expect("lock");
        let gl_status: String = conn
            .query_row(
                "SELECT status FROM vouchers WHERE id = ?1",
                [pc3_posted.gl_voucher_id.expect("gl id").0.to_string()],
                |r| r.get(0),
            )
            .expect("gl status");
        assert_eq!(gl_status, "VOIDED");
    }

    // Physical DELETE on cash_vouchers must abort via trg_cash_vouchers_no_delete.
    let writer = pool.writer(&cid.0.to_string()).expect("writer");
    let del_res = writer.write_immediate(move |tx| {
        tx.execute(
            "DELETE FROM cash_vouchers WHERE id = ?1",
            [pc3.id.0.to_string()],
        )?;
        Ok(())
    });
    assert!(matches!(
        del_res,
        Err(StoreError::Sqlite(SqliteError::SqliteFailure(_, _)))
    ));
}

#[test]
fn sqlite_cash_uow_bank_reconciliation_void_block_and_company_isolation() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid_a = CompanyId(Uuid::from_u128(0xC010));
    let cid_b = CompanyId(Uuid::from_u128(0xC020));
    let maker = UserId(Uuid::from_u128(0xA021));
    let checker = UserId(Uuid::from_u128(0xA022));
    let voider = UserId(Uuid::from_u128(0xA023));
    let clock: Arc<dyn Clock> = Arc::new(FixedClock("2027-07-15T10:00:00Z"));

    for cid in [cid_a, cid_b] {
        seed_company_gl(
            &pool,
            cid,
            AccountingRegime::Tt99_2025,
            "VND",
            None,
            default_coa_seed(AccountingRegime::Tt99_2025),
        )
        .expect("seed gl");
    }

    let svc = CashService::new(
        SqliteCashUnitOfWork::new(Arc::clone(&pool), Arc::clone(&clock)),
        Arc::clone(&clock),
    );

    let bank = svc
        .create_bank_account(
            actor(cid_a, checker, Role::ClientAccountant),
            CreateBankAccountInput {
                bank_acc_no: "1121-001".to_owned(),
                bank_name: "Vietcombank".to_owned(),
                currency_code: "VND".to_owned(),
                gl_account_code: "1121".to_owned(),
                overdraft_limit: money("2000000"),
            },
        )
        .expect("create bank");

    let dup_bank = svc.create_bank_account(
        actor(cid_a, checker, Role::ClientAccountant),
        CreateBankAccountInput {
            bank_acc_no: "1121-001".to_owned(),
            bank_name: "Vietcombank".to_owned(),
            currency_code: "VND".to_owned(),
            gl_account_code: "1121".to_owned(),
            overdraft_limit: Money::ZERO,
        },
    );
    assert!(matches!(dup_bank, Err(AppError::Conflict(_))));

    // BC 10,000,000 + BN 11,000,000 (allowed via 2M overdraft limit -> -1,000,000).
    let bc = svc
        .create_cash_draft(
            actor(cid_a, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::CreditAdvice,
                bank_account_id: Some(bank.id),
                cash_account_code: "1121".to_owned(),
                counterpart_account_code: "131".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("10000000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Customer transfer".to_owned(),
                supplier_tax_code: None,
                invoice_ref: Some("INV-77".to_owned()),
            },
        )
        .expect("create bc");
    svc.post_cash_voucher(
        actor(cid_a, checker, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: bc.id,
        },
    )
    .expect("post bc");

    let bn = svc
        .create_cash_draft(
            actor(cid_a, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::DebitAdvice,
                bank_account_id: Some(bank.id),
                cash_account_code: "1121".to_owned(),
                counterpart_account_code: "331".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("11000000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Vendor wire".to_owned(),
                supplier_tax_code: Some("0309998887".to_owned()),
                invoice_ref: Some("UNC-77".to_owned()),
            },
        )
        .expect("create bn");
    let bn_posted = svc
        .post_cash_voucher(
            actor(cid_a, checker, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: bn.id,
            },
        )
        .expect("post bn");
    assert!(bn_posted.vat_deductible);
    assert!(bn_posted.cit_deductible);

    assert_eq!(
        svc.get_cash_balance(actor(cid_a, checker, Role::Auditor), "1121")
            .expect("bank bal")
            .balance_vnd,
        money("-1000000")
    );

    // Import statements & auto-match both BC and BN.
    let imported = svc
        .import_bank_statements(
            actor(cid_a, maker, Role::JuniorDataEntry),
            ImportBankStatementsInput {
                bank_account_id: bank.id,
                lines: vec![
                    BankStatementLineInput {
                        tx_date: "2027-07-15".to_owned(),
                        is_credit: true,
                        amount: money("10000000"),
                        description: "CR INV-77".to_owned(),
                        reference: Some("INV-77".to_owned()),
                    },
                    BankStatementLineInput {
                        tx_date: "2027-07-15".to_owned(),
                        is_credit: false,
                        amount: money("11000000"),
                        description: "DR vendor".to_owned(),
                        reference: None,
                    },
                ],
            },
        )
        .expect("import statements");
    assert_eq!(imported.imported_count, 2);
    assert_eq!(imported.matched_count, 2);

    // Voiding reconciled BC must return Conflict.
    let void_matched = svc.void_cash_voucher(
        actor(cid_a, voider, Role::ChiefAccountant),
        VoidCashVoucherInput {
            cash_voucher_id: bc.id,
            reason: "Try voiding matched".to_owned(),
        },
    );
    assert!(matches!(void_matched, Err(AppError::Conflict(_))));

    // Company B isolation: zero bank accounts and zero balance from Company A.
    assert!(
        svc.list_bank_accounts(actor(cid_b, checker, Role::Auditor))
            .expect("list b")
            .is_empty()
    );
    assert_eq!(
        svc.get_cash_balance(actor(cid_b, checker, Role::Auditor), "1121")
            .expect("bal b")
            .balance_vnd,
        Money::ZERO
    );
    assert!(matches!(
        svc.post_cash_voucher(
            actor(cid_b, checker, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: bc.id
            }
        ),
        Err(AppError::NotFound(_))
    ));
}
