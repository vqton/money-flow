mod support;

use std::sync::Arc;

use app::gl::dto::{CreateDraftInput, CreateDraftLineInput, PostVoucherInput, VoidVoucherInput};
use app::gl::ports::{CompanyGlConfig, StoredPeriod, StoredVoucher, StoredVoucherLine};
use app::gl::{GlService, GlUseCases, create_draft, post_voucher, void_voucher};
use app::{AppError, Clock};
use domain::AccountingError;
use domain::Money;
use domain::auth::Role;
use domain::gl::VoucherStatus;
use domain::gl::account::AccountingRegime;
use domain::gl::period::AccountingPeriod;

use support::{FakeClock, FakeGlUow, actor, company_id, money, user_id, voucher_id};

fn balanced_vnd_lines(amount: &str) -> Vec<CreateDraftLineInput> {
    let amt = money(amount);
    vec![
        CreateDraftLineInput::vnd_debit("1111", amt).expect("vnd debit"),
        CreateDraftLineInput::vnd_credit("5111", amt).expect("vnd credit"),
    ]
}

fn draft_input(posting_date: &str, amount: &str) -> CreateDraftInput {
    CreateDraftInput {
        voucher_type: "PKT".to_owned(),
        posting_date: posting_date.to_owned(),
        description: "Cash revenue".to_owned(),
        intercompany: false,
        lines: balanced_vnd_lines(amount),
    }
}

#[test]
fn nominal_voucher_lifecycle_create_post_void() {
    let co = company_id(1);
    let junior = user_id(10);
    let chief_post = user_id(20);
    let chief_void = user_id(30);

    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock_impl = Arc::new(FakeClock::new("2027-07-10T01:00:00Z"));
    let clock: Arc<dyn Clock> = clock_impl.clone();

    let mut line_dr = CreateDraftLineInput::vnd_debit(" 1111 ", money("10000000")).expect("dr");
    line_dr.dim_dept = Some("SALES".to_owned());
    line_dr.dim_project = Some("PRJ-01".to_owned());
    let mut line_cr = CreateDraftLineInput::vnd_credit("5111", money("10000000")).expect("cr");
    line_cr.branch_id = Some("HN".to_owned());

    let created = create_draft(
        &uow,
        &clock,
        actor(co, junior, Role::JuniorDataEntry),
        CreateDraftInput {
            voucher_type: " pkt ".to_owned(),
            posting_date: " 2027-07-15 ".to_owned(),
            description: "Retail cash sales".to_owned(),
            intercompany: true,
            lines: vec![line_dr, line_cr],
        },
    )
    .expect("create_draft should succeed");

    assert_eq!(created.company_id, co);
    assert_eq!(created.voucher_type, "PKT");
    assert_eq!(created.period_year, 2027);
    assert_eq!(created.period_month, 7);
    assert_eq!(created.posting_date, "2027-07-15");
    assert_eq!(created.status, VoucherStatus::Draft);
    assert_eq!(created.total_amount, money("10000000"));
    assert!(created.intercompany);
    assert_eq!(created.maker_id, junior);
    assert_eq!(created.checker_id, None);
    assert_eq!(created.voided_by, None);
    assert_eq!(created.created_at, "2027-07-10T01:00:00Z");
    assert_eq!(created.posted_at, None);
    assert_eq!(created.voided_at, None);
    assert_eq!(created.lines.len(), 2);
    assert_eq!(created.lines[0].line_no, 1);
    assert_eq!(created.lines[0].account_code, "1111");
    assert_eq!(created.lines[0].dim_dept.as_deref(), Some("SALES"));
    assert_eq!(created.lines[0].dim_project.as_deref(), Some("PRJ-01"));
    assert_eq!(created.lines[1].line_no, 2);
    assert_eq!(created.lines[1].branch_id.as_deref(), Some("HN"));

    clock_impl.set("2027-07-10T02:00:00Z");
    let posted = post_voucher(
        &uow,
        &clock,
        actor(co, chief_post, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: created.id,
        },
    )
    .expect("post_voucher should succeed");

    assert_eq!(
        posted.status,
        VoucherStatus::Posted {
            voucher_number: "PKT-202707-0001".to_owned()
        }
    );
    assert_eq!(posted.maker_id, junior);
    assert_eq!(posted.checker_id, Some(chief_post));
    assert_eq!(posted.posted_at.as_deref(), Some("2027-07-10T02:00:00Z"));

    clock_impl.set("2027-07-10T03:00:00Z");
    let voided = void_voucher(
        &uow,
        &clock,
        actor(co, chief_void, Role::ChiefAccountant),
        VoidVoucherInput {
            voucher_id: created.id,
            reason: "  duplicate entry  ".to_owned(),
        },
    )
    .expect("void_voucher should succeed");

    assert_eq!(
        voided.status,
        VoucherStatus::Voided {
            voucher_number: "PKT-202707-0001".to_owned(),
            reason: "duplicate entry".to_owned()
        }
    );
    assert_eq!(voided.voided_by, Some(chief_void));
    assert_eq!(voided.voided_at.as_deref(), Some("2027-07-10T03:00:00Z"));
    assert_eq!(voided.lines.len(), 2);

    let persisted = uow.get_voucher(co, created.id).expect("persisted voucher");
    assert_eq!(persisted.lines.len(), 2);
    assert_eq!(persisted.status, voided.status);

    let logs = uow.audit_logs();
    assert_eq!(logs.len(), 3);
    assert_eq!(logs[0].action, "CREATE_VOUCHER");
    assert_eq!(logs[0].company_id, Some(co));
    assert_eq!(logs[0].actor, junior);
    assert_eq!(logs[0].entity_type, "voucher");
    assert_eq!(logs[0].entity_id, created.id.to_string());
    assert!(logs[0].details.contains("\"voucher_type\":\"PKT\""));
    assert!(logs[0].details.contains("\"total_amount\":\"10000000\""));
    assert!(logs[0].details.contains("\"line_count\":2"));
    assert!(logs[0].details.contains("\"intercompany\":true"));

    assert_eq!(logs[1].action, "POST_VOUCHER");
    assert_eq!(logs[1].actor, chief_post);
    assert!(
        logs[1]
            .details
            .contains("\"voucher_number\":\"PKT-202707-0001\"")
    );

    assert_eq!(logs[2].action, "VOID_VOUCHER");
    assert_eq!(logs[2].actor, chief_void);
    assert!(logs[2].details.contains("\"reason\":\"duplicate entry\""));
}

#[test]
fn gl_service_trait_object_executes_voucher_use_cases() {
    let co = company_id(2);
    let maker = user_id(11);
    let checker = user_id(21);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-11T09:00:00Z"));
    let svc: Arc<dyn GlUseCases> = Arc::new(GlService::new(uow.clone(), clock));

    let draft = svc
        .create_draft(
            actor(co, maker, Role::ClientAccountant),
            draft_input("2027-07-11", "5000000"),
        )
        .expect("service create_draft");
    let posted = svc
        .post_voucher(
            actor(co, checker, Role::ChiefAccountant),
            PostVoucherInput {
                voucher_id: draft.id,
            },
        )
        .expect("service post_voucher");
    let voided = svc
        .void_voucher(
            actor(co, checker, Role::ChiefAccountant),
            VoidVoucherInput {
                voucher_id: draft.id,
                reason: "reversed \"by\" request\nline2".to_owned(),
            },
        )
        .expect("service void_voucher");

    assert!(matches!(posted.status, VoucherStatus::Posted { .. }));
    assert!(matches!(voided.status, VoucherStatus::Voided { .. }));

    let logs = uow.audit_logs();
    assert_eq!(logs.len(), 3);
    assert!(
        logs[2]
            .details
            .contains("\"reason\":\"reversed \\\"by\\\" request\\nline2\"")
    );
}

#[test]
fn gapless_voucher_numbering_is_scoped_by_type_and_period() {
    let co = company_id(3);
    let maker = user_id(12);
    let chief = user_id(22);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    let mut d1 = draft_input("2027-07-01", "1000");
    d1.voucher_type = "PKT".to_owned();
    let v1 = create_draft(&uow, &clock, actor(co, maker, Role::JuniorDataEntry), d1).expect("d1");

    let mut d2 = draft_input("2027-07-02", "2000");
    d2.voucher_type = "PKT".to_owned();
    let v2 = create_draft(&uow, &clock, actor(co, maker, Role::JuniorDataEntry), d2).expect("d2");

    let mut d3 = draft_input("2027-07-03", "3000");
    d3.voucher_type = "PT".to_owned();
    let v3 = create_draft(&uow, &clock, actor(co, maker, Role::JuniorDataEntry), d3).expect("d3");

    let mut d4 = draft_input("2027-08-01", "4000");
    d4.voucher_type = "PKT".to_owned();
    let v4 = create_draft(&uow, &clock, actor(co, maker, Role::JuniorDataEntry), d4).expect("d4");

    let p1 = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput { voucher_id: v1.id },
    )
    .expect("p1");
    let p2 = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput { voucher_id: v2.id },
    )
    .expect("p2");
    let p3 = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput { voucher_id: v3.id },
    )
    .expect("p3");
    let p4 = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput { voucher_id: v4.id },
    )
    .expect("p4");

    assert_eq!(
        p1.status,
        VoucherStatus::Posted {
            voucher_number: "PKT-202707-0001".to_owned()
        }
    );
    assert_eq!(
        p2.status,
        VoucherStatus::Posted {
            voucher_number: "PKT-202707-0002".to_owned()
        }
    );
    assert_eq!(
        p3.status,
        VoucherStatus::Posted {
            voucher_number: "PT-202707-0001".to_owned()
        }
    );
    assert_eq!(
        p4.status,
        VoucherStatus::Posted {
            voucher_number: "PKT-202708-0001".to_owned()
        }
    );
}

#[test]
fn fx_translation_valid_and_half_up_rounding() {
    let co = company_id(4);
    let maker = user_id(13);
    let chief = user_id(23);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    // 10,000 USD * 25,400 = 254,000,000 VND
    let usd_draft = create_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "FX export receipt".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::fx_debit(
                    " 1122 ",
                    " usd ",
                    money("10000"),
                    money("25400"),
                    money("254000000"),
                ),
                CreateDraftLineInput::fx_credit(
                    "5111",
                    "USD",
                    money("10000"),
                    money("25400"),
                    money("254000000"),
                ),
            ],
        },
    )
    .expect("valid FX draft");

    assert_eq!(usd_draft.total_amount, money("254000000"));
    assert_eq!(usd_draft.lines[0].account_code, "1122");
    assert_eq!(usd_draft.lines[0].currency_code, "USD");
    assert_eq!(usd_draft.lines[0].orig_amount, money("10000"));
    assert_eq!(usd_draft.lines[0].fx_rate, money("25400"));

    let posted = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: usd_draft.id,
        },
    )
    .expect("post FX draft");
    assert!(matches!(posted.status, VoucherStatus::Posted { .. }));

    // 100 EUR * 25400.005 = 2540000.5 -> half-up rounds to 2540001 VND
    let rounded_draft = create_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-16".to_owned(),
            description: "Half-up FX rounding".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::fx_debit(
                    "1122",
                    "EUR",
                    money("100"),
                    money("25400.005"),
                    money("2540001"),
                ),
                CreateDraftLineInput::vnd_credit("5111", money("2540001")).expect("vnd credit"),
            ],
        },
    )
    .expect("half-up rounded FX draft");
    assert_eq!(rounded_draft.total_amount, money("2540001"));
}

#[test]
fn fx_validation_rejects_mismatched_translation_and_bad_rates() {
    let co = company_id(5);
    let maker = user_id(14);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));
    let maker_ctx = actor(co, maker, Role::JuniorDataEntry);

    // Mismatched debit != round_half_up_0(orig_amount * fx_rate)
    let mismatch = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "Bad FX translation".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::fx_debit(
                    "1122",
                    "USD",
                    money("10000"),
                    money("25400"),
                    money("254000001"),
                ),
                CreateDraftLineInput::vnd_credit("5111", money("254000001")).expect("cr"),
            ],
        },
    );
    assert!(matches!(mismatch, Err(AppError::Validation(_))));

    // VND line with fx_rate != 1
    let bad_vnd_rate = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "VND with rate 2".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::fx_debit(
                    "1111",
                    "VND",
                    money("1000"),
                    money("2"),
                    money("2000"),
                ),
                CreateDraftLineInput::vnd_credit("5111", money("2000")).expect("cr"),
            ],
        },
    );
    assert!(matches!(bad_vnd_rate, Err(AppError::Validation(_))));

    // Fractional VND debit/credit
    let fractional_vnd = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "Fractional VND".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::fx_debit(
                    "1122",
                    "USD",
                    money("1"),
                    money("25400.5"),
                    money("25400.5"),
                ),
                CreateDraftLineInput::vnd_credit("5111", money("25400.5")).expect("cr"),
            ],
        },
    );
    assert!(matches!(fractional_vnd, Err(AppError::Validation(_))));

    // Zero fx_rate and negative fx_rate
    for bad_rate in ["0", "-25400"] {
        let res = create_draft(
            &uow,
            &clock,
            maker_ctx,
            CreateDraftInput {
                voucher_type: "PKT".to_owned(),
                posting_date: "2027-07-15".to_owned(),
                description: "Bad rate".to_owned(),
                intercompany: false,
                lines: vec![
                    CreateDraftLineInput::fx_debit(
                        "1122",
                        "USD",
                        money("10"),
                        money(bad_rate),
                        money("254000"),
                    ),
                    CreateDraftLineInput::vnd_credit("5111", money("254000")).expect("cr"),
                ],
            },
        );
        assert!(matches!(res, Err(AppError::Validation(_))));
    }

    // Invalid currency code
    for bad_ccy in ["US", "USDD", "12A"] {
        let res = create_draft(
            &uow,
            &clock,
            maker_ctx,
            CreateDraftInput {
                voucher_type: "PKT".to_owned(),
                posting_date: "2027-07-15".to_owned(),
                description: "Bad currency".to_owned(),
                intercompany: false,
                lines: vec![
                    CreateDraftLineInput::fx_debit(
                        "1122",
                        bad_ccy,
                        money("10"),
                        money("25400"),
                        money("254000"),
                    ),
                    CreateDraftLineInput::vnd_credit("5111", money("254000")).expect("cr"),
                ],
            },
        );
        assert!(matches!(res, Err(AppError::Validation(_))));
    }

    // Negative orig_amount
    let neg_orig = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "Negative orig_amount".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::fx_debit(
                    "1122",
                    "USD",
                    money("-10"),
                    money("25400"),
                    money("254000"),
                ),
                CreateDraftLineInput::vnd_credit("5111", money("254000")).expect("cr"),
            ],
        },
    );
    assert_eq!(
        neg_orig,
        Err(AppError::Domain(AccountingError::NegativeAmount))
    );

    // Non-"VND" company functional currency fails
    let non_vnd_co = company_id(6);
    uow.seed_company(CompanyGlConfig {
        company_id: non_vnd_co,
        regime: AccountingRegime::Tt99_2025,
        functional_currency: "USD".to_owned(),
        approval_threshold: None,
    });
    uow.seed_accounts(non_vnd_co, &["1111", "5111"]);
    let non_vnd_res = create_draft(
        &uow,
        &clock,
        actor(non_vnd_co, maker, Role::JuniorDataEntry),
        draft_input("2027-07-15", "1000"),
    );
    assert!(matches!(non_vnd_res, Err(AppError::Validation(_))));
}

#[test]
fn post_voucher_rejects_tampered_persisted_fx_draft() {
    let co = company_id(7);
    let maker = user_id(15);
    let chief = user_id(25);
    let vid = voucher_id(700);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    // Simulate a corrupted/tampered persisted FX draft where debit != orig_amount * fx_rate
    uow.insert_raw_voucher(
        co,
        StoredVoucher {
            id: vid,
            company_id: co,
            voucher_type: "PKT".to_owned(),
            period_year: 2027,
            period_month: 7,
            posting_date: "2027-07-15".to_owned(),
            description: "Tampered FX draft".to_owned(),
            status: VoucherStatus::Draft,
            intercompany: false,
            maker_id: maker,
            checker_id: None,
            voided_by: None,
            created_at: "2027-07-15T09:00:00Z".to_owned(),
            posted_at: None,
            voided_at: None,
            lines: vec![
                StoredVoucherLine {
                    line_no: 1,
                    account_code: "1122".to_owned(),
                    currency_code: "USD".to_owned(),
                    orig_amount: money("100"),
                    fx_rate: money("25000"),
                    debit: money("9999999"),
                    credit: Money::ZERO,
                    dim_dept: None,
                    dim_project: None,
                    branch_id: None,
                },
                StoredVoucherLine {
                    line_no: 2,
                    account_code: "5111".to_owned(),
                    currency_code: "VND".to_owned(),
                    orig_amount: money("9999999"),
                    fx_rate: money("1"),
                    debit: Money::ZERO,
                    credit: money("9999999"),
                    dim_dept: None,
                    dim_project: None,
                    branch_id: None,
                },
            ],
        },
    );

    let res = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput { voucher_id: vid },
    );
    assert!(matches!(res, Err(AppError::Validation(_))));
    assert_eq!(uow.sequence_value(co, "PKT", 2027, 7), 0);
    assert_eq!(
        uow.get_voucher(co, vid).expect("voucher").status,
        VoucherStatus::Draft
    );
}

#[test]
fn double_entry_and_input_validation_failures() {
    let co = company_id(8);
    let maker = user_id(16);
    let chief = user_id(26);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));
    let maker_ctx = actor(co, maker, Role::JuniorDataEntry);

    // < 2 lines -> TooFewLines
    let res = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "One line".to_owned(),
            intercompany: false,
            lines: vec![CreateDraftLineInput::vnd_debit("1111", money("1000")).expect("dr")],
        },
    );
    assert_eq!(res, Err(AppError::Domain(AccountingError::TooFewLines)));

    // Negative amount -> NegativeAmount
    let res = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "Negative".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::vnd_debit("1111", money("-100")).expect("dr"),
                CreateDraftLineInput::vnd_credit("5111", money("-100")).expect("cr"),
            ],
        },
    );
    assert_eq!(res, Err(AppError::Domain(AccountingError::NegativeAmount)));

    // Dual-side -> DualSide
    let mut dual = CreateDraftLineInput::vnd_debit("1111", money("1000")).expect("dr");
    dual.credit = money("500");
    let res = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "Dual".to_owned(),
            intercompany: false,
            lines: vec![
                dual,
                CreateDraftLineInput::vnd_credit("5111", money("500")).expect("cr"),
            ],
        },
    );
    assert_eq!(res, Err(AppError::Domain(AccountingError::DualSide)));

    // Zero line -> ZeroLine
    let res = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "Zero line".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::vnd_debit("1111", Money::ZERO).expect("dr"),
                CreateDraftLineInput::vnd_credit("5111", money("1000")).expect("cr"),
            ],
        },
    );
    assert_eq!(res, Err(AppError::Domain(AccountingError::ZeroLine)));

    // Empty account code -> EmptyAccount
    let res = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "Empty account".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::vnd_debit("   ", money("1000")).expect("dr"),
                CreateDraftLineInput::vnd_credit("5111", money("1000")).expect("cr"),
            ],
        },
    );
    assert_eq!(res, Err(AppError::Domain(AccountingError::EmptyAccount)));

    // Unbalanced -> Unbalanced
    let res = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "Unbalanced".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::vnd_debit("1111", money("1000")).expect("dr"),
                CreateDraftLineInput::vnd_credit("5111", money("900")).expect("cr"),
            ],
        },
    );
    assert_eq!(res, Err(AppError::Domain(AccountingError::Unbalanced)));

    // Unknown COA account -> Validation
    let res = create_draft(
        &uow,
        &clock,
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "Unknown account".to_owned(),
            intercompany: false,
            lines: vec![
                CreateDraftLineInput::vnd_debit("9999", money("1000")).expect("dr"),
                CreateDraftLineInput::vnd_credit("5111", money("1000")).expect("cr"),
            ],
        },
    );
    assert!(matches!(res, Err(AppError::Validation(_))));

    // Invalid posting_date cases -> Validation
    for bad_date in [
        "2027-02-29",
        "2027-04-31",
        "2027-13-01",
        "1899-12-31",
        "2027/07/15",
    ] {
        let res = create_draft(&uow, &clock, maker_ctx, draft_input(bad_date, "1000"));
        assert!(matches!(res, Err(AppError::Validation(_))));
    }

    // Leap-year date succeeds
    let leap_draft = create_draft(&uow, &clock, maker_ctx, draft_input("2024-02-29", "1000"))
        .expect("leap year date should succeed");
    assert_eq!(leap_draft.period_year, 2024);
    assert_eq!(leap_draft.period_month, 2);

    // Invalid voucher_type -> Validation
    for bad_type in ["", "   ", "PKT-01", "12345678901234567"] {
        let mut input = draft_input("2027-07-15", "1000");
        input.voucher_type = bad_type.to_owned();
        let res = create_draft(&uow, &clock, maker_ctx, input);
        assert!(matches!(res, Err(AppError::Validation(_))));
    }

    // Account missing on post_voucher -> Validation
    let valid_draft =
        create_draft(&uow, &clock, maker_ctx, draft_input("2027-07-15", "1000")).expect("draft");
    uow.remove_account(co, "5111");
    let post_missing_coa = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: valid_draft.id,
        },
    );
    assert!(matches!(post_missing_coa, Err(AppError::Validation(_))));
}

#[test]
fn rbac_rejects_unauthorized_roles_on_voucher_ops() {
    let co = company_id(9);
    let maker = user_id(17);
    let chief = user_id(27);
    let outsider = user_id(99);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    for role in [Role::SystemAdmin, Role::FirmOwner, Role::Auditor] {
        let res = create_draft(
            &uow,
            &clock,
            actor(co, outsider, role),
            draft_input("2027-07-15", "1000"),
        );
        assert!(matches!(res, Err(AppError::Forbidden(_))));
    }

    let draft = create_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        draft_input("2027-07-15", "1000"),
    )
    .expect("junior create_draft");

    for role in [
        Role::SystemAdmin,
        Role::FirmOwner,
        Role::Auditor,
        Role::JuniorDataEntry,
    ] {
        let res = post_voucher(
            &uow,
            &clock,
            actor(co, outsider, role),
            PostVoucherInput {
                voucher_id: draft.id,
            },
        );
        assert!(matches!(res, Err(AppError::Forbidden(_))));
    }

    let posted = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft.id,
        },
    )
    .expect("chief post");

    for role in [
        Role::SystemAdmin,
        Role::FirmOwner,
        Role::Auditor,
        Role::JuniorDataEntry,
        Role::ClientAccountant,
    ] {
        let res = void_voucher(
            &uow,
            &clock,
            actor(co, outsider, role),
            VoidVoucherInput {
                voucher_id: posted.id,
                reason: "unauthorized void".to_owned(),
            },
        );
        assert!(matches!(res, Err(AppError::Forbidden(_))));
    }
}

#[test]
fn sod_option_a_threshold_none_requires_chief_and_maker_checker() {
    let co = company_id(10);
    let client = user_id(18);
    let chief_a = user_id(28);
    let chief_b = user_id(29);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    let draft = create_draft(
        &uow,
        &clock,
        actor(co, chief_a, Role::ChiefAccountant),
        draft_input("2027-07-15", "1000"),
    )
    .expect("chief creates draft");

    // ClientAccountant rejected even for tiny amount when threshold is None
    let client_post = post_voucher(
        &uow,
        &clock,
        actor(co, client, Role::ClientAccountant),
        PostVoucherInput {
            voucher_id: draft.id,
        },
    );
    assert!(matches!(client_post, Err(AppError::Forbidden(_))));

    // ChiefAccountant who is maker rejected on self-post
    let self_post = post_voucher(
        &uow,
        &clock,
        actor(co, chief_a, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft.id,
        },
    );
    assert!(matches!(self_post, Err(AppError::Forbidden(_))));

    // Different ChiefAccountant succeeds
    let posted = post_voucher(
        &uow,
        &clock,
        actor(co, chief_b, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft.id,
        },
    )
    .expect("other chief posts");
    assert!(matches!(posted.status, VoucherStatus::Posted { .. }));

    // Maker cannot void their own posted voucher even if ChiefAccountant
    let self_void = void_voucher(
        &uow,
        &clock,
        actor(co, chief_a, Role::ChiefAccountant),
        VoidVoucherInput {
            voucher_id: draft.id,
            reason: "self void attempt".to_owned(),
        },
    );
    assert!(matches!(self_void, Err(AppError::Forbidden(_))));
}

#[test]
fn sod_option_b_threshold_allows_client_self_post_below_threshold_only() {
    let co = company_id(11);
    let client = user_id(31);
    let chief_other = user_id(32);
    let uow = FakeGlUow::with_seeded_company(co, Some(money("50000000")));
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    // Below threshold: 25,000,000 < 50,000,000 -> ClientAccountant self-post allowed
    let below = create_draft(
        &uow,
        &clock,
        actor(co, client, Role::ClientAccountant),
        draft_input("2027-07-15", "25000000"),
    )
    .expect("below draft");
    let posted_below = post_voucher(
        &uow,
        &clock,
        actor(co, client, Role::ClientAccountant),
        PostVoucherInput {
            voucher_id: below.id,
        },
    )
    .expect("client self-post below threshold");
    assert_eq!(posted_below.maker_id, client);
    assert_eq!(posted_below.checker_id, Some(client));

    // ClientAccountant still cannot void even below threshold
    let client_void = void_voucher(
        &uow,
        &clock,
        actor(co, client, Role::ClientAccountant),
        VoidVoucherInput {
            voucher_id: below.id,
            reason: "client cannot void".to_owned(),
        },
    );
    assert!(matches!(client_void, Err(AppError::Forbidden(_))));

    // At threshold: 50,000,000 >= 50,000,000 -> ClientAccountant rejected, ChiefAccountant != maker allowed
    let at_threshold = create_draft(
        &uow,
        &clock,
        actor(co, client, Role::ClientAccountant),
        draft_input("2027-07-15", "50000000"),
    )
    .expect("at threshold draft");
    let client_at = post_voucher(
        &uow,
        &clock,
        actor(co, client, Role::ClientAccountant),
        PostVoucherInput {
            voucher_id: at_threshold.id,
        },
    );
    assert!(matches!(client_at, Err(AppError::Forbidden(_))));

    let chief_at = post_voucher(
        &uow,
        &clock,
        actor(co, chief_other, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: at_threshold.id,
        },
    )
    .expect("chief posts at threshold");
    assert!(matches!(chief_at.status, VoucherStatus::Posted { .. }));
}

#[test]
fn lifecycle_conflicts_not_found_and_void_metadata() {
    let co = company_id(12);
    let maker = user_id(41);
    let chief = user_id(42);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    // Missing company -> NotFound
    let missing_co = company_id(999);
    let missing_co_res = create_draft(
        &uow,
        &clock,
        actor(missing_co, maker, Role::JuniorDataEntry),
        draft_input("2027-07-15", "1000"),
    );
    assert!(matches!(missing_co_res, Err(AppError::NotFound(_))));

    // Missing voucher -> NotFound
    let missing_post = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: voucher_id(999),
        },
    );
    assert!(matches!(missing_post, Err(AppError::NotFound(_))));

    let draft = create_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        draft_input("2027-07-15", "1000"),
    )
    .expect("draft");

    // Voiding Draft -> Conflict
    let void_draft = void_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        VoidVoucherInput {
            voucher_id: draft.id,
            reason: "cannot void draft".to_owned(),
        },
    );
    assert!(matches!(void_draft, Err(AppError::Conflict(_))));

    // Post draft
    post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft.id,
        },
    )
    .expect("post");

    // Re-posting Posted -> Conflict
    let repost = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft.id,
        },
    );
    assert!(matches!(repost, Err(AppError::Conflict(_))));

    // Blank void reason -> VoidMetadataMissing
    for blank in ["", "   \t\n  "] {
        let blank_void = void_voucher(
            &uow,
            &clock,
            actor(co, chief, Role::ChiefAccountant),
            VoidVoucherInput {
                voucher_id: draft.id,
                reason: blank.to_owned(),
            },
        );
        assert_eq!(
            blank_void,
            Err(AppError::Domain(AccountingError::VoidMetadataMissing))
        );
    }

    // Void posted voucher
    void_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        VoidVoucherInput {
            voucher_id: draft.id,
            reason: "valid void".to_owned(),
        },
    )
    .expect("void");

    // Posting Voided -> Conflict
    let post_voided = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft.id,
        },
    );
    assert!(matches!(post_voided, Err(AppError::Conflict(_))));

    // Re-voiding Voided -> AlreadyVoided
    let revoid = void_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        VoidVoucherInput {
            voucher_id: draft.id,
            reason: "second void".to_owned(),
        },
    );
    assert_eq!(
        revoid,
        Err(AppError::Domain(AccountingError::AlreadyVoided))
    );
}

#[test]
fn tenant_isolation_blocks_cross_company_access_and_mismatches() {
    let co_a = company_id(13);
    let co_b = company_id(14);
    let maker = user_id(51);
    let chief = user_id(52);
    let uow = FakeGlUow::with_seeded_company(co_a, None);
    uow.seed_company(CompanyGlConfig {
        company_id: co_b,
        regime: AccountingRegime::Tt99_2025,
        functional_currency: "VND".to_owned(),
        approval_threshold: None,
    });
    uow.seed_accounts(co_b, &["1111", "5111"]);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    let draft_a = create_draft(
        &uow,
        &clock,
        actor(co_a, maker, Role::JuniorDataEntry),
        draft_input("2027-07-15", "1000"),
    )
    .expect("draft in co_a");

    // Cross-tenant post/void via co_b returns NotFound
    let cross_post = post_voucher(
        &uow,
        &clock,
        actor(co_b, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft_a.id,
        },
    );
    assert!(matches!(cross_post, Err(AppError::NotFound(_))));

    // Mismatched voucher.company_id in storage triggers TenantMismatch
    let tampered_vid = voucher_id(801);
    uow.insert_raw_voucher(
        co_b,
        StoredVoucher {
            id: tampered_vid,
            company_id: co_a,
            voucher_type: "PKT".to_owned(),
            period_year: 2027,
            period_month: 7,
            posting_date: "2027-07-15".to_owned(),
            description: "Mismatched voucher tenant".to_owned(),
            status: VoucherStatus::Draft,
            intercompany: false,
            maker_id: maker,
            checker_id: None,
            voided_by: None,
            created_at: "2027-07-15T09:00:00Z".to_owned(),
            posted_at: None,
            voided_at: None,
            lines: draft_a.lines.clone(),
        },
    );
    let mismatch_voucher = post_voucher(
        &uow,
        &clock,
        actor(co_b, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: tampered_vid,
        },
    );
    assert_eq!(
        mismatch_voucher,
        Err(AppError::Domain(AccountingError::TenantMismatch))
    );

    // Mismatched stored_period.company_id triggers TenantMismatch
    uow.insert_raw_period(
        co_a,
        StoredPeriod {
            company_id: co_b,
            period: AccountingPeriod::open(2027, 7).expect("open"),
            closed_by: None,
            closed_at: None,
        },
    );
    let mismatch_period = post_voucher(
        &uow,
        &clock,
        actor(co_a, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft_a.id,
        },
    );
    assert_eq!(
        mismatch_period,
        Err(AppError::Domain(AccountingError::TenantMismatch))
    );

    // Mismatched company_config.company_id triggers TenantMismatch
    let co_bad = company_id(15);
    uow.seed_company_under_key(
        co_bad,
        CompanyGlConfig {
            company_id: co_a,
            regime: AccountingRegime::Tt99_2025,
            functional_currency: "VND".to_owned(),
            approval_threshold: None,
        },
    );
    let mismatch_cfg = create_draft(
        &uow,
        &clock,
        actor(co_bad, maker, Role::JuniorDataEntry),
        draft_input("2027-07-15", "1000"),
    );
    assert_eq!(
        mismatch_cfg,
        Err(AppError::Domain(AccountingError::TenantMismatch))
    );
}

#[test]
fn audit_failure_rolls_back_post_voucher_with_zero_sequence_gaps() {
    let co = company_id(16);
    let maker = user_id(61);
    let chief = user_id(62);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    let draft = create_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        draft_input("2027-07-15", "5000000"),
    )
    .expect("create_draft");

    uow.set_fail_audit_on(Some("POST_VOUCHER"));
    let failed_post = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft.id,
        },
    );
    assert!(matches!(failed_post, Err(AppError::Storage(_))));

    // Verify full rollback: voucher remains Draft, sequence counter is still 0, only CREATE_VOUCHER audit exists
    let stored = uow.get_voucher(co, draft.id).expect("voucher still exists");
    assert_eq!(stored.status, VoucherStatus::Draft);
    assert_eq!(stored.checker_id, None);
    assert_eq!(stored.posted_at, None);
    assert_eq!(uow.sequence_value(co, "PKT", 2027, 7), 0);
    let logs = uow.audit_logs();
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].action, "CREATE_VOUCHER");

    // Clear audit failure and retry: sequence MUST start at 0001 (zero numbering gaps)
    uow.set_fail_audit_on(None);
    let posted = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft.id,
        },
    )
    .expect("retry post_voucher succeeds");
    assert_eq!(
        posted.status,
        VoucherStatus::Posted {
            voucher_number: "PKT-202707-0001".to_owned()
        }
    );
    assert_eq!(uow.sequence_value(co, "PKT", 2027, 7), 1);
    assert_eq!(uow.audit_logs().len(), 2);
}

#[test]
fn audit_failure_rolls_back_create_draft_and_void_voucher() {
    let co = company_id(17);
    let maker = user_id(71);
    let chief = user_id(72);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-15T10:00:00Z"));

    // Rollback on create_draft
    uow.set_fail_audit_on(Some("CREATE_VOUCHER"));
    let failed_create = create_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        draft_input("2027-07-15", "2000"),
    );
    assert!(matches!(failed_create, Err(AppError::Storage(_))));
    assert_eq!(uow.voucher_count(), 0);
    assert!(uow.audit_logs().is_empty());

    // Create & post cleanly, then fail audit on void_voucher
    uow.set_fail_audit_on(None);
    let draft = create_draft(
        &uow,
        &clock,
        actor(co, maker, Role::JuniorDataEntry),
        draft_input("2027-07-15", "2000"),
    )
    .expect("create");
    post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft.id,
        },
    )
    .expect("post");

    uow.set_fail_audit_on(Some("VOID_VOUCHER"));
    let failed_void = void_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        VoidVoucherInput {
            voucher_id: draft.id,
            reason: "rollback void".to_owned(),
        },
    );
    assert!(matches!(failed_void, Err(AppError::Storage(_))));

    let stored = uow.get_voucher(co, draft.id).expect("voucher exists");
    assert_eq!(
        stored.status,
        VoucherStatus::Posted {
            voucher_number: "PKT-202707-0001".to_owned()
        }
    );
    assert_eq!(stored.voided_by, None);
    assert_eq!(stored.voided_at, None);
    assert_eq!(uow.audit_logs().len(), 2);
}
