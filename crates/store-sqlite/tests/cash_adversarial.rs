//! Gate 2 adversarial concurrency, FX rounding, and statutory compliance probes for Cash & Bank.

use std::sync::{Arc, Barrier};
use std::thread;

use app::cash::dto::{
    BankStatementLineInput, CreateBankAccountInput, CreateCashDraftInput,
    ImportBankStatementsInput, PostCashVoucherInput,
};
use app::cash::{CashService, CashUseCases};
use app::error::AppError;
use app::gl::dto::ActorContext;
use app::ports::Clock;
use domain::auth::Role;
use domain::cash::{CashVoucherKind, MatchConfidence};
use domain::gl::VoucherStatus;
use domain::gl::account::AccountingRegime;
use domain::{AccountingError, CompanyId, Money, UserId};
use store_sqlite::cash::SqliteCashUnitOfWork;
use store_sqlite::connection::SqliteConfig;
use store_sqlite::gl::{default_coa_seed, read_trial_balance, seed_company_gl};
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
    Money::parse_exact(raw).expect("valid decimal")
}

fn actor(company_id: CompanyId, user_id: UserId, role: Role) -> ActorContext {
    ActorContext {
        company_id,
        user_id,
        role,
    }
}

#[test]
fn concurrent_post_cash_voucher_serializes_via_begin_immediate_and_prevents_negative_balance() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::from_u128(0xC101));
    let maker = UserId(Uuid::from_u128(0xA101));
    let checker_1 = UserId(Uuid::from_u128(0xA102));
    let checker_2 = UserId(Uuid::from_u128(0xA103));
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

    let svc = Arc::new(CashService::new(
        SqliteCashUnitOfWork::new(Arc::clone(&pool), Arc::clone(&clock)),
        Arc::clone(&clock),
    ));

    // Seed 1111 = 600,000 VND.
    let pt = svc
        .create_cash_draft(
            actor(cid, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::Receipt,
                bank_account_id: None,
                cash_account_code: "1111".to_owned(),
                counterpart_account_code: "5111".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("600000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Seed 600k".to_owned(),
                supplier_tax_code: None,
                invoice_ref: None,
            },
        )
        .expect("pt draft");
    svc.post_cash_voucher(
        actor(cid, checker_1, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: pt.id,
        },
    )
    .expect("post pt");

    // Two competing PC drafts of 400,000 VND each against 600,000 VND balance.
    let pc_a = svc
        .create_cash_draft(
            actor(cid, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::Payment,
                bank_account_id: None,
                cash_account_code: "1111".to_owned(),
                counterpart_account_code: "642".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("400000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Competing PC A".to_owned(),
                supplier_tax_code: None,
                invoice_ref: None,
            },
        )
        .expect("pc_a draft");
    let pc_b = svc
        .create_cash_draft(
            actor(cid, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::Payment,
                bank_account_id: None,
                cash_account_code: "1111".to_owned(),
                counterpart_account_code: "642".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("400000"),
                fx_rate: money("1"),
                posting_date: "2027-07-15".to_owned(),
                description: "Competing PC B".to_owned(),
                supplier_tax_code: None,
                invoice_ref: None,
            },
        )
        .expect("pc_b draft");

    let barrier = Arc::new(Barrier::new(2));
    let svc_a = Arc::clone(&svc);
    let svc_b = Arc::clone(&svc);
    let b_a = Arc::clone(&barrier);
    let b_b = Arc::clone(&barrier);

    let h_a = thread::spawn(move || {
        b_a.wait();
        svc_a.post_cash_voucher(
            actor(cid, checker_1, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: pc_a.id,
            },
        )
    });
    let h_b = thread::spawn(move || {
        b_b.wait();
        svc_b.post_cash_voucher(
            actor(cid, checker_2, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: pc_b.id,
            },
        )
    });

    let res_a = h_a.join().expect("thread A joined");
    let res_b = h_b.join().expect("thread B joined");

    let mut successes = 0;
    let mut neg_cash_errs = 0;
    for res in [res_a, res_b] {
        match res {
            Ok(out) => {
                assert_eq!(
                    out.status,
                    VoucherStatus::Posted {
                        voucher_number: "PC-202707-0001".to_owned()
                    }
                );
                successes += 1;
            }
            Err(AppError::Domain(AccountingError::NegativeCashBalance(acct))) => {
                assert_eq!(acct, "1111");
                neg_cash_errs += 1;
            }
            other => panic!("unexpected result: {other:?}"),
        }
    }
    assert_eq!(successes, 1, "exactly one PC post must succeed");
    assert_eq!(
        neg_cash_errs, 1,
        "exactly one PC post must fail BR-CASH-001"
    );

    // Balance must be 200,000 VND (never negative) and only 1 PC sequence consumed.
    assert_eq!(
        svc.get_cash_balance(actor(cid, checker_1, Role::Auditor), "1111")
            .expect("balance")
            .balance_vnd,
        money("200000")
    );

    let reader = pool.reader(&cid.0.to_string()).expect("reader");
    let conn = reader.lock().expect("lock");
    let pc_seq: i64 = conn
        .query_row(
            "SELECT last_seq FROM voucher_sequences WHERE voucher_type = 'PC'",
            [],
            |r| r.get(0),
        )
        .expect("pc seq");
    assert_eq!(pc_seq, 1);

    let draft_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM cash_vouchers WHERE kind = 'PC' AND status = 'DRAFT'",
            [],
            |r| r.get(0),
        )
        .expect("draft count");
    assert_eq!(draft_count, 1);
}

#[test]
fn fx_cash_voucher_half_up_rounding_and_gl_trial_balance_equilibrium() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::from_u128(0xC102));
    let maker = UserId(Uuid::from_u128(0xA201));
    let checker = UserId(Uuid::from_u128(0xA202));
    let clock: Arc<dyn Clock> = Arc::new(FixedClock("2027-07-15T10:00:00Z"));

    seed_company_gl(
        &pool,
        cid,
        AccountingRegime::Tt99_2025,
        "VND",
        None,
        &[
            ("1122", "Tien gui ngan hang USD", "Debit"),
            ("131", "Phai thu khach hang", "Debit"),
            ("5111", "Doanh thu", "Credit"),
        ],
    )
    .expect("seed gl");

    let svc = CashService::new(
        SqliteCashUnitOfWork::new(Arc::clone(&pool), Arc::clone(&clock)),
        Arc::clone(&clock),
    );

    let usd_bank = svc
        .create_bank_account(
            actor(cid, checker, Role::ClientAccountant),
            CreateBankAccountInput {
                bank_acc_no: "USD-001".to_owned(),
                bank_name: "VCB USD".to_owned(),
                currency_code: "USD".to_owned(),
                gl_account_code: "1122".to_owned(),
                overdraft_limit: Money::ZERO,
            },
        )
        .expect("create usd bank");

    // 100.005 * 25001 = 2,500,225.005 -> half-up = 2,500,225
    let bc1 = svc
        .create_cash_draft(
            actor(cid, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::CreditAdvice,
                bank_account_id: Some(usd_bank.id),
                cash_account_code: "1122".to_owned(),
                counterpart_account_code: "131".to_owned(),
                currency_code: "USD".to_owned(),
                orig_amount: money("100.005"),
                fx_rate: money("25001"),
                posting_date: "2027-07-15".to_owned(),
                description: "USD receipt 1".to_owned(),
                supplier_tax_code: None,
                invoice_ref: Some("FX-1".to_owned()),
            },
        )
        .expect("bc1");
    assert_eq!(bc1.amount_vnd, money("2500225"));

    // 10.5 * 25001 = 262,510.5 -> half-up = 262,511
    let bc2 = svc
        .create_cash_draft(
            actor(cid, maker, Role::JuniorDataEntry),
            CreateCashDraftInput {
                kind: CashVoucherKind::CreditAdvice,
                bank_account_id: Some(usd_bank.id),
                cash_account_code: "1122".to_owned(),
                counterpart_account_code: "5111".to_owned(),
                currency_code: "USD".to_owned(),
                orig_amount: money("10.5"),
                fx_rate: money("25001"),
                posting_date: "2027-07-15".to_owned(),
                description: "USD receipt 2".to_owned(),
                supplier_tax_code: None,
                invoice_ref: Some("FX-2".to_owned()),
            },
        )
        .expect("bc2");
    assert_eq!(bc2.amount_vnd, money("262511"));

    svc.post_cash_voucher(
        actor(cid, checker, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: bc1.id,
        },
    )
    .expect("post bc1");
    svc.post_cash_voucher(
        actor(cid, checker, Role::ChiefAccountant),
        PostCashVoucherInput {
            cash_voucher_id: bc2.id,
        },
    )
    .expect("post bc2");

    let tb = read_trial_balance(&pool, cid, 2027, 7).expect("trial balance");
    let total_dr: Money = tb.iter().fold(Money::ZERO, |acc, r| acc + r.debit_total);
    let total_cr: Money = tb.iter().fold(Money::ZERO, |acc, r| acc + r.credit_total);
    assert_eq!(total_dr, total_cr);
    assert_eq!(total_dr, money("2762736"));
}

#[test]
fn br_cash_002_same_day_split_boundary_whitespace_mst_and_pt_isolation() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::from_u128(0xC103));
    let maker = UserId(Uuid::from_u128(0xA301));
    let checker = UserId(Uuid::from_u128(0xA302));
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

    // Seed 30M cash AND post a 3M PT receipt WITH the same supplier tax code.
    // PT receipts must NOT pollute PC same-day aggregate!
    for (amt, mst) in [("30000000", None), ("3000000", Some(" 0312345678 "))] {
        let pt = svc
            .create_cash_draft(
                actor(cid, maker, Role::JuniorDataEntry),
                CreateCashDraftInput {
                    kind: CashVoucherKind::Receipt,
                    bank_account_id: None,
                    cash_account_code: "1111".to_owned(),
                    counterpart_account_code: "5111".to_owned(),
                    currency_code: "VND".to_owned(),
                    orig_amount: money(amt),
                    fx_rate: money("1"),
                    posting_date: "2027-07-15".to_owned(),
                    description: "Seed receipt".to_owned(),
                    supplier_tax_code: mst.map(str::to_owned),
                    invoice_ref: None,
                },
            )
            .expect("pt");
        svc.post_cash_voucher(
            actor(cid, checker, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: pt.id,
            },
        )
        .expect("post pt");
    }

    let post_pc = |amount: &str, date: &str, mst: Option<&str>| {
        let draft = svc
            .create_cash_draft(
                actor(cid, maker, Role::JuniorDataEntry),
                CreateCashDraftInput {
                    kind: CashVoucherKind::Payment,
                    bank_account_id: None,
                    cash_account_code: "1111".to_owned(),
                    counterpart_account_code: "642".to_owned(),
                    currency_code: "VND".to_owned(),
                    orig_amount: money(amount),
                    fx_rate: money("1"),
                    posting_date: date.to_owned(),
                    description: "Split PC test".to_owned(),
                    supplier_tax_code: mst.map(str::to_owned),
                    invoice_ref: None,
                },
            )
            .expect("pc draft");
        svc.post_cash_voucher(
            actor(cid, checker, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: draft.id,
            },
        )
        .expect("post pc")
    };

    // 2,499,999 + 2,500,000 = 4,999,999 < 5,000,000 -> BOTH deductible (despite PT 3M same MST!)
    let p1 = post_pc("2499999", "2027-07-15", Some(" 0312345678 "));
    assert!(p1.vat_deductible && p1.cit_deductible);
    let p2 = post_pc("2500000", "2027-07-15", Some("0312345678"));
    assert!(p2.vat_deductible && p2.cit_deductible);

    // + 1 VND = 5,000,000 -> NON-deductible!
    let p3 = post_pc("1", "2027-07-15", Some("  0312345678  "));
    assert!(!p3.vat_deductible && !p3.cit_deductible);
    assert_eq!(
        p3.compliance_reason.as_deref(),
        Some("CASH_DAILY_AGGREGATE_GE_5M_VND")
    );

    // Different supplier on same day -> fresh aggregate -> deductible
    let other_supplier = post_pc("2499999", "2027-07-15", Some("0399999999"));
    assert!(other_supplier.vat_deductible && other_supplier.cit_deductible);
    // + 2,500,001 = 5,000,000 for 0399999999 -> NON-deductible!
    let other_supplier_hit = post_pc("2500001", "2027-07-15", Some(" 0399999999 "));
    assert!(!other_supplier_hit.vat_deductible && !other_supplier_hit.cit_deductible);
    assert_eq!(
        other_supplier_hit.compliance_reason.as_deref(),
        Some("CASH_DAILY_AGGREGATE_GE_5M_VND")
    );

    // Same supplier 0312345678 on NEXT day -> fresh aggregate -> deductible
    let next_day = post_pc("4999999", "2027-07-16", Some("0312345678"));
    assert!(next_day.vat_deductible && next_day.cit_deductible);
}

#[test]
fn br_cash_003_sqlite_pass1_disambiguates_pass2_and_skips_unmatched_duplicates() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::from_u128(0xC104));
    let maker = UserId(Uuid::from_u128(0xA401));
    let checker = UserId(Uuid::from_u128(0xA402));
    let clock: Arc<dyn Clock> = Arc::new(FixedClock("2027-07-20T10:00:00Z"));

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

    let bank = svc
        .create_bank_account(
            actor(cid, checker, Role::ClientAccountant),
            CreateBankAccountInput {
                bank_acc_no: "1121-MATCH".to_owned(),
                bank_name: "ACB".to_owned(),
                currency_code: "VND".to_owned(),
                gl_account_code: "1121".to_owned(),
                overdraft_limit: money("5000000"),
            },
        )
        .expect("bank");

    // 2 BC vouchers on 2027-07-20 for 1,000,000 VND: one with ref REF-A, one without ref.
    let mut bc_ids = Vec::new();
    for inv_ref in [Some("REF-A"), None] {
        let bc = svc
            .create_cash_draft(
                actor(cid, maker, Role::JuniorDataEntry),
                CreateCashDraftInput {
                    kind: CashVoucherKind::CreditAdvice,
                    bank_account_id: Some(bank.id),
                    cash_account_code: "1121".to_owned(),
                    counterpart_account_code: "131".to_owned(),
                    currency_code: "VND".to_owned(),
                    orig_amount: money("1000000"),
                    fx_rate: money("1"),
                    posting_date: "2027-07-20".to_owned(),
                    description: "Same day BC".to_owned(),
                    supplier_tax_code: None,
                    invoice_ref: inv_ref.map(str::to_owned),
                },
            )
            .expect("bc");
        svc.post_cash_voucher(
            actor(cid, checker, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: bc.id,
            },
        )
        .expect("post bc");
        bc_ids.push(bc.id);
    }

    // 2 BN vouchers on 2027-07-21 for 500,000 VND: NEITHER has ref -> ambiguous!
    for _ in 0..2 {
        let bn = svc
            .create_cash_draft(
                actor(cid, maker, Role::JuniorDataEntry),
                CreateCashDraftInput {
                    kind: CashVoucherKind::DebitAdvice,
                    bank_account_id: Some(bank.id),
                    cash_account_code: "1121".to_owned(),
                    counterpart_account_code: "331".to_owned(),
                    currency_code: "VND".to_owned(),
                    orig_amount: money("500000"),
                    fx_rate: money("1"),
                    posting_date: "2027-07-21".to_owned(),
                    description: "Dup BN".to_owned(),
                    supplier_tax_code: None,
                    invoice_ref: None,
                },
            )
            .expect("bn");
        svc.post_cash_voucher(
            actor(cid, checker, Role::ChiefAccountant),
            PostCashVoucherInput {
                cash_voucher_id: bn.id,
            },
        )
        .expect("post bn");
    }

    let import = svc
        .import_bank_statements(
            actor(cid, maker, Role::JuniorDataEntry),
            ImportBankStatementsInput {
                bank_account_id: bank.id,
                lines: vec![
                    BankStatementLineInput {
                        tx_date: "2027-07-20".to_owned(),
                        is_credit: true,
                        amount: money("1000000"),
                        description: "Ref A".to_owned(),
                        reference: Some("  REF-A  ".to_owned()),
                    },
                    BankStatementLineInput {
                        tx_date: "2027-07-20".to_owned(),
                        is_credit: true,
                        amount: money("1000000"),
                        description: "No ref".to_owned(),
                        reference: None,
                    },
                    BankStatementLineInput {
                        tx_date: "2027-07-21".to_owned(),
                        is_credit: false,
                        amount: money("500000"),
                        description: "Dup 1".to_owned(),
                        reference: None,
                    },
                    BankStatementLineInput {
                        tx_date: "2027-07-21".to_owned(),
                        is_credit: false,
                        amount: money("500000"),
                        description: "Dup 2".to_owned(),
                        reference: None,
                    },
                ],
            },
        )
        .expect("import");

    assert_eq!(import.imported_count, 4);
    assert_eq!(import.matched_count, 2);
    assert!(
        import.matches.iter().any(
            |m| m.cash_voucher_id == bc_ids[0] && m.confidence == MatchConfidence::ExactWithRef
        )
    );
    assert!(import.matches.iter().any(|m| {
        m.cash_voucher_id == bc_ids[1] && m.confidence == MatchConfidence::ExactAmountAndDate
    }));
}
