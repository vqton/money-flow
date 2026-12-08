mod support;

use std::sync::Arc;

use app::gl::dto::{
    ClosePeriodInput, CreateDraftInput, CreateDraftLineInput, PostVoucherInput, ReopenPeriodInput,
    VoidVoucherInput,
};
use app::gl::ports::{CompanyGlConfig, StoredPeriod};
use app::gl::{
    GlService, GlUseCases, close_period, create_draft, post_voucher, reopen_period, void_voucher,
};
use app::{AppError, Clock};
use domain::AccountingError;
use domain::auth::Role;
use domain::gl::VoucherStatus;
use domain::gl::account::AccountingRegime;
use domain::gl::period::AccountingPeriod;

use support::{FakeClock, FakeGlUow, actor, company_id, money, user_id};

fn draft_for_date(posting_date: &str, amount: &str) -> CreateDraftInput {
    let amt = money(amount);
    CreateDraftInput {
        voucher_type: "PKT".to_owned(),
        posting_date: posting_date.to_owned(),
        description: "Period lock test voucher".to_owned(),
        intercompany: false,
        lines: vec![
            CreateDraftLineInput::vnd_debit("1111", amt).expect("vnd debit"),
            CreateDraftLineInput::vnd_credit("5111", amt).expect("vnd credit"),
        ],
    }
}

#[test]
fn nominal_period_close_and_reopen_lifecycle() {
    let co = company_id(101);
    let chief = user_id(110);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock_impl = Arc::new(FakeClock::new("2027-08-01T08:00:00Z"));
    let clock: Arc<dyn Clock> = clock_impl.clone();

    let closed = close_period(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        ClosePeriodInput {
            year: 2027,
            month: 7,
        },
    )
    .expect("close_period should succeed");

    assert_eq!(closed.company_id, co);
    assert_eq!(closed.year, 2027);
    assert_eq!(closed.month, 7);
    assert!(closed.is_closed);
    assert_eq!(closed.closed_by, Some(chief));
    assert_eq!(closed.closed_at.as_deref(), Some("2027-08-01T08:00:00Z"));

    clock_impl.set("2027-08-02T09:30:00Z");
    let reopened = reopen_period(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        ReopenPeriodInput {
            year: 2027,
            month: 7,
            reason: "  late vendor invoice  ".to_owned(),
        },
    )
    .expect("reopen_period should succeed");

    assert_eq!(reopened.company_id, co);
    assert_eq!(reopened.year, 2027);
    assert_eq!(reopened.month, 7);
    assert!(!reopened.is_closed);
    assert_eq!(reopened.closed_by, None);
    assert_eq!(reopened.closed_at, None);

    let logs = uow.audit_logs();
    assert_eq!(logs.len(), 2);
    assert_eq!(logs[0].action, "PERIOD_CLOSE");
    assert_eq!(logs[0].company_id, Some(co));
    assert_eq!(logs[0].actor, chief);
    assert_eq!(logs[0].entity_type, "accounting_period");
    assert_eq!(logs[0].entity_id, "2027-07");
    assert!(logs[0].details.contains("\"period\":\"2027-07\""));
    assert!(
        logs[0]
            .details
            .contains("\"closed_at\":\"2027-08-01T08:00:00Z\"")
    );

    assert_eq!(logs[1].action, "PERIOD_REOPEN");
    assert_eq!(logs[1].company_id, Some(co));
    assert_eq!(logs[1].actor, chief);
    assert_eq!(logs[1].entity_type, "accounting_period");
    assert_eq!(logs[1].entity_id, "2027-07");
    assert!(logs[1].details.contains("\"period\":\"2027-07\""));
    assert!(
        logs[1]
            .details
            .contains("\"reason\":\"late vendor invoice\"")
    );
    assert!(
        logs[1]
            .details
            .contains("\"reopened_at\":\"2027-08-02T09:30:00Z\"")
    );
}

#[test]
fn gl_service_trait_object_executes_period_use_cases() {
    let co = company_id(102);
    let chief = user_id(111);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-08-01T10:00:00Z"));
    let svc: Arc<dyn GlUseCases> = Arc::new(GlService::new(uow.clone(), clock));

    let closed = svc
        .close_period(
            actor(co, chief, Role::ChiefAccountant),
            ClosePeriodInput {
                year: 2027,
                month: 7,
            },
        )
        .expect("service close_period");
    assert!(closed.is_closed);

    let reopened = svc
        .reopen_period(
            actor(co, chief, Role::ChiefAccountant),
            ReopenPeriodInput {
                year: 2027,
                month: 7,
                reason: "adjust \"accrual\"".to_owned(),
            },
        )
        .expect("service reopen_period");
    assert!(!reopened.is_closed);

    let logs = uow.audit_logs();
    assert_eq!(logs.len(), 2);
    assert!(
        logs[1]
            .details
            .contains("\"reason\":\"adjust \\\"accrual\\\"\"")
    );
}

#[test]
fn rbac_rejects_non_chief_roles_on_close_and_reopen() {
    let co = company_id(103);
    let chief = user_id(112);
    let non_chief = user_id(199);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-08-01T10:00:00Z"));

    for role in [
        Role::ClientAccountant,
        Role::JuniorDataEntry,
        Role::FirmOwner,
        Role::SystemAdmin,
        Role::Auditor,
    ] {
        let close_res = close_period(
            &uow,
            &clock,
            actor(co, non_chief, role),
            ClosePeriodInput {
                year: 2027,
                month: 7,
            },
        );
        assert!(matches!(close_res, Err(AppError::Forbidden(_))));
    }

    close_period(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        ClosePeriodInput {
            year: 2027,
            month: 7,
        },
    )
    .expect("chief closes");

    for role in [
        Role::ClientAccountant,
        Role::JuniorDataEntry,
        Role::FirmOwner,
        Role::SystemAdmin,
        Role::Auditor,
    ] {
        let reopen_res = reopen_period(
            &uow,
            &clock,
            actor(co, non_chief, role),
            ReopenPeriodInput {
                year: 2027,
                month: 7,
                reason: "unauthorized reopen".to_owned(),
            },
        );
        assert!(matches!(reopen_res, Err(AppError::Forbidden(_))));
    }
}

#[test]
fn period_invalid_transitions_and_input_validation() {
    let co = company_id(104);
    let chief = user_id(113);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-08-01T10:00:00Z"));
    let chief_ctx = actor(co, chief, Role::ChiefAccountant);

    // Reopening an uncreated period -> NotFound
    let reopen_missing = reopen_period(
        &uow,
        &clock,
        chief_ctx,
        ReopenPeriodInput {
            year: 2027,
            month: 7,
            reason: "missing period".to_owned(),
        },
    );
    assert!(matches!(reopen_missing, Err(AppError::NotFound(_))));

    // Close (2027, 7)
    close_period(
        &uow,
        &clock,
        chief_ctx,
        ClosePeriodInput {
            year: 2027,
            month: 7,
        },
    )
    .expect("close");

    // Closing an already closed period -> PeriodStateUnchanged
    let double_close = close_period(
        &uow,
        &clock,
        chief_ctx,
        ClosePeriodInput {
            year: 2027,
            month: 7,
        },
    );
    assert_eq!(
        double_close,
        Err(AppError::Domain(AccountingError::PeriodStateUnchanged))
    );

    // Reopening with blank reason -> VoidMetadataMissing
    for blank in ["", "   \t  "] {
        let blank_reopen = reopen_period(
            &uow,
            &clock,
            chief_ctx,
            ReopenPeriodInput {
                year: 2027,
                month: 7,
                reason: blank.to_owned(),
            },
        );
        assert_eq!(
            blank_reopen,
            Err(AppError::Domain(AccountingError::VoidMetadataMissing))
        );
    }

    // Reopen (2027, 7), then reopen again -> PeriodStateUnchanged
    reopen_period(
        &uow,
        &clock,
        chief_ctx,
        ReopenPeriodInput {
            year: 2027,
            month: 7,
            reason: "adjustments".to_owned(),
        },
    )
    .expect("reopen");
    let double_reopen = reopen_period(
        &uow,
        &clock,
        chief_ctx,
        ReopenPeriodInput {
            year: 2027,
            month: 7,
            reason: "already open".to_owned(),
        },
    );
    assert_eq!(
        double_reopen,
        Err(AppError::Domain(AccountingError::PeriodStateUnchanged))
    );

    // Invalid months (0, 13) -> InvalidAmount
    for bad_month in [0_u8, 13_u8] {
        let close_bad = close_period(
            &uow,
            &clock,
            chief_ctx,
            ClosePeriodInput {
                year: 2027,
                month: bad_month,
            },
        );
        assert_eq!(
            close_bad,
            Err(AppError::Domain(AccountingError::InvalidAmount))
        );

        let reopen_bad = reopen_period(
            &uow,
            &clock,
            chief_ctx,
            ReopenPeriodInput {
                year: 2027,
                month: bad_month,
                reason: "bad month".to_owned(),
            },
        );
        assert_eq!(
            reopen_bad,
            Err(AppError::Domain(AccountingError::InvalidAmount))
        );
    }

    // Out-of-range years (1899, 10000) -> Validation
    for bad_year in [1899_i32, 10000_i32] {
        let close_bad = close_period(
            &uow,
            &clock,
            chief_ctx,
            ClosePeriodInput {
                year: bad_year,
                month: 7,
            },
        );
        assert!(matches!(close_bad, Err(AppError::Validation(_))));

        let reopen_bad = reopen_period(
            &uow,
            &clock,
            chief_ctx,
            ReopenPeriodInput {
                year: bad_year,
                month: 7,
                reason: "bad year".to_owned(),
            },
        );
        assert!(matches!(reopen_bad, Err(AppError::Validation(_))));
    }

    // Missing company -> NotFound
    let missing_co = company_id(998);
    let close_missing_co = close_period(
        &uow,
        &clock,
        actor(missing_co, chief, Role::ChiefAccountant),
        ClosePeriodInput {
            year: 2027,
            month: 7,
        },
    );
    assert!(matches!(close_missing_co, Err(AppError::NotFound(_))));
}

#[test]
fn period_lock_allows_draft_but_blocks_post_and_void_until_reopened() {
    let co = company_id(105);
    let junior = user_id(114);
    let chief = user_id(115);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-20T10:00:00Z"));

    // Create and post one voucher while 2027-07 is open
    let v_posted_before_close = create_draft(
        &uow,
        &clock,
        actor(co, junior, Role::JuniorDataEntry),
        draft_for_date("2027-07-10", "1000000"),
    )
    .expect("create v1");
    post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: v_posted_before_close.id,
        },
    )
    .expect("post v1");

    // Close 2027-07
    close_period(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        ClosePeriodInput {
            year: 2027,
            month: 7,
        },
    )
    .expect("close 2027-07");

    // Creating a draft in closed 2027-07 MUST still succeed
    let draft_in_closed = create_draft(
        &uow,
        &clock,
        actor(co, junior, Role::JuniorDataEntry),
        draft_for_date("2027-07-20", "2000000"),
    )
    .expect("create_draft allowed in closed period");
    assert_eq!(draft_in_closed.status, VoucherStatus::Draft);

    let logs_before_blocked_ops = uow.audit_logs().len();

    // Posting draft in closed 2027-07 fails with PeriodClosed("2027-07")
    let blocked_post = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft_in_closed.id,
        },
    );
    assert_eq!(
        blocked_post,
        Err(AppError::Domain(AccountingError::PeriodClosed(
            "2027-07".to_owned()
        )))
    );
    assert_eq!(uow.sequence_value(co, "PKT", 2027, 7), 1);
    assert_eq!(
        uow.get_voucher(co, draft_in_closed.id)
            .expect("draft")
            .status,
        VoucherStatus::Draft
    );
    assert_eq!(uow.audit_logs().len(), logs_before_blocked_ops);

    // Voiding posted voucher in closed 2027-07 fails with PeriodClosed("2027-07")
    let blocked_void = void_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        VoidVoucherInput {
            voucher_id: v_posted_before_close.id,
            reason: "blocked by period lock".to_owned(),
        },
    );
    assert_eq!(
        blocked_void,
        Err(AppError::Domain(AccountingError::PeriodClosed(
            "2027-07".to_owned()
        )))
    );
    assert_eq!(
        uow.get_voucher(co, v_posted_before_close.id)
            .expect("posted")
            .status,
        VoucherStatus::Posted {
            voucher_number: "PKT-202707-0001".to_owned()
        }
    );
    assert_eq!(uow.audit_logs().len(), logs_before_blocked_ops);

    // Reopen 2027-07 -> both post_voucher and void_voucher succeed
    reopen_period(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        ReopenPeriodInput {
            year: 2027,
            month: 7,
            reason: "audit adjustment".to_owned(),
        },
    )
    .expect("reopen 2027-07");

    let posted_after_reopen = post_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft_in_closed.id,
        },
    )
    .expect("post after reopen");
    assert_eq!(
        posted_after_reopen.status,
        VoucherStatus::Posted {
            voucher_number: "PKT-202707-0002".to_owned()
        }
    );

    let voided_after_reopen = void_voucher(
        &uow,
        &clock,
        actor(co, chief, Role::ChiefAccountant),
        VoidVoucherInput {
            voucher_id: v_posted_before_close.id,
            reason: "void after reopen".to_owned(),
        },
    )
    .expect("void after reopen");
    assert!(matches!(
        voided_after_reopen.status,
        VoucherStatus::Voided { .. }
    ));
}

#[test]
fn audit_failure_rolls_back_close_and_reopen_period() {
    let co = company_id(106);
    let chief = user_id(116);
    let uow = FakeGlUow::with_seeded_company(co, None);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-08-01T10:00:00Z"));
    let chief_ctx = actor(co, chief, Role::ChiefAccountant);

    // Rollback on close_period
    uow.set_fail_audit_on(Some("PERIOD_CLOSE"));
    let failed_close = close_period(
        &uow,
        &clock,
        chief_ctx,
        ClosePeriodInput {
            year: 2027,
            month: 7,
        },
    );
    assert!(matches!(failed_close, Err(AppError::Storage(_))));
    assert!(uow.get_period(co, 2027, 7).is_none());
    assert!(uow.audit_logs().is_empty());

    // Close cleanly, then rollback on reopen_period
    uow.set_fail_audit_on(None);
    close_period(
        &uow,
        &clock,
        chief_ctx,
        ClosePeriodInput {
            year: 2027,
            month: 7,
        },
    )
    .expect("clean close");

    uow.set_fail_audit_on(Some("PERIOD_REOPEN"));
    let failed_reopen = reopen_period(
        &uow,
        &clock,
        chief_ctx,
        ReopenPeriodInput {
            year: 2027,
            month: 7,
            reason: "should roll back".to_owned(),
        },
    );
    assert!(matches!(failed_reopen, Err(AppError::Storage(_))));

    let persisted = uow.get_period(co, 2027, 7).expect("period remains closed");
    assert!(persisted.period.is_closed);
    assert_eq!(persisted.closed_by, Some(chief));
    assert_eq!(persisted.closed_at.as_deref(), Some("2027-08-01T10:00:00Z"));
    assert_eq!(uow.audit_logs().len(), 1);
    assert_eq!(uow.audit_logs()[0].action, "PERIOD_CLOSE");
}

#[test]
fn period_ops_reject_cross_tenant_and_mismatched_records() {
    let co_a = company_id(107);
    let co_b = company_id(108);
    let junior = user_id(117);
    let chief = user_id(118);
    let uow = FakeGlUow::with_seeded_company(co_a, None);
    uow.seed_company(CompanyGlConfig {
        company_id: co_b,
        regime: AccountingRegime::Tt99_2025,
        functional_currency: "VND".to_owned(),
        approval_threshold: None,
    });
    uow.seed_accounts(co_b, &["1111", "5111"]);
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new("2027-07-25T10:00:00Z"));

    // Closing 2027-07 for co_a does not close 2027-07 for co_b
    close_period(
        &uow,
        &clock,
        actor(co_a, chief, Role::ChiefAccountant),
        ClosePeriodInput {
            year: 2027,
            month: 7,
        },
    )
    .expect("close co_a");

    let draft_b = create_draft(
        &uow,
        &clock,
        actor(co_b, junior, Role::JuniorDataEntry),
        draft_for_date("2027-07-25", "500000"),
    )
    .expect("draft co_b");
    let posted_b = post_voucher(
        &uow,
        &clock,
        actor(co_b, chief, Role::ChiefAccountant),
        PostVoucherInput {
            voucher_id: draft_b.id,
        },
    )
    .expect("co_b remains open");
    assert!(matches!(posted_b.status, VoucherStatus::Posted { .. }));

    // Mismatched stored_period.company_id -> TenantMismatch on close_period and reopen_period
    let co_bad_period = company_id(109);
    uow.seed_company(CompanyGlConfig {
        company_id: co_bad_period,
        regime: AccountingRegime::Tt99_2025,
        functional_currency: "VND".to_owned(),
        approval_threshold: None,
    });
    uow.insert_raw_period(
        co_bad_period,
        StoredPeriod {
            company_id: co_a,
            period: AccountingPeriod::open(2027, 7)
                .expect("open")
                .close()
                .expect("close"),
            closed_by: Some(chief),
            closed_at: Some("2027-07-25T09:00:00Z".to_owned()),
        },
    );

    let mismatch_reopen = reopen_period(
        &uow,
        &clock,
        actor(co_bad_period, chief, Role::ChiefAccountant),
        ReopenPeriodInput {
            year: 2027,
            month: 7,
            reason: "tenant mismatch".to_owned(),
        },
    );
    assert_eq!(
        mismatch_reopen,
        Err(AppError::Domain(AccountingError::TenantMismatch))
    );

    let mismatch_close = close_period(
        &uow,
        &clock,
        actor(co_bad_period, chief, Role::ChiefAccountant),
        ClosePeriodInput {
            year: 2027,
            month: 7,
        },
    );
    assert_eq!(
        mismatch_close,
        Err(AppError::Domain(AccountingError::TenantMismatch))
    );

    // Mismatched company_config.company_id -> TenantMismatch
    let co_bad_cfg = company_id(110);
    uow.seed_company_under_key(
        co_bad_cfg,
        CompanyGlConfig {
            company_id: co_a,
            regime: AccountingRegime::Tt99_2025,
            functional_currency: "VND".to_owned(),
            approval_threshold: None,
        },
    );
    let mismatch_cfg = close_period(
        &uow,
        &clock,
        actor(co_bad_cfg, chief, Role::ChiefAccountant),
        ClosePeriodInput {
            year: 2027,
            month: 8,
        },
    );
    assert_eq!(
        mismatch_cfg,
        Err(AppError::Domain(AccountingError::TenantMismatch))
    );
}
