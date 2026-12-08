use domain::AccountingError;
use domain::Money;
use domain::cash::{
    CashVoucherKind, DeferredPaymentStatus, NON_CASH_THRESHOLD_VND, evaluate_deferred_overdue,
    evaluate_non_cash_compliance, validate_sufficient_balance,
};
use rust_decimal::Decimal;

fn money(v: i64) -> Money {
    Money::from_decimal(Decimal::new(v, 0))
}

#[test]
fn br_cash_001_negative_cash_and_overdraft_boundaries() {
    assert_eq!(NON_CASH_THRESHOLD_VND, 5_000_000);

    // Exact cash depletion succeeds (3M - 3M = 0)
    assert_eq!(
        validate_sufficient_balance("1111", money(3_000_000), money(3_000_000), Money::ZERO),
        Ok(Money::ZERO)
    );

    // Cash shortfall fails with NegativeCashBalance("1111")
    assert_eq!(
        validate_sufficient_balance("1111", money(3_000_000), money(3_500_000), Money::ZERO),
        Err(AccountingError::NegativeCashBalance("1111".to_owned()))
    );

    // Bank account with overdraft limit 2M allows 1M - 2.5M = -1.5M
    assert_eq!(
        validate_sufficient_balance("1121", money(1_000_000), money(2_500_000), money(2_000_000)),
        Ok(money(-1_500_000))
    );

    // Bank account exceeding overdraft limit fails (-1.5M + 2M = 0.5M < 0.6M)
    assert_eq!(
        validate_sufficient_balance("1121", money(-1_500_000), money(600_000), money(2_000_000)),
        Err(AccountingError::NegativeCashBalance("1121".to_owned()))
    );

    // Negative outflow or negative overdraft limit rejected
    assert_eq!(
        validate_sufficient_balance("1111", money(1_000_000), money(-1), Money::ZERO),
        Err(AccountingError::NegativeAmount)
    );
    assert_eq!(
        validate_sufficient_balance("1121", money(1_000_000), money(100), money(-50)),
        Err(AccountingError::NegativeAmount)
    );
    assert_eq!(
        validate_sufficient_balance("  ", money(1_000_000), money(100), Money::ZERO),
        Err(AccountingError::EmptyAccount)
    );
}

#[test]
fn br_cash_002_single_and_daily_aggregate_threshold() {
    // Below 5M single cash payment passes
    let under = evaluate_non_cash_compliance(
        CashVoucherKind::Payment,
        money(4_999_999),
        Money::ZERO,
        true,
    )
    .expect("valid evaluation");
    assert!(under.vat_deductible);
    assert!(under.cit_deductible);
    assert!(!under.exceeds_threshold);
    assert_eq!(under.aggregated_daily_cash_vnd, money(4_999_999));
    assert_eq!(under.reason_code, None);

    // Exact 5M single cash payment fails VAT & CIT
    let at_threshold = evaluate_non_cash_compliance(
        CashVoucherKind::Payment,
        money(5_000_000),
        Money::ZERO,
        false,
    )
    .expect("valid evaluation");
    assert!(!at_threshold.vat_deductible);
    assert!(!at_threshold.cit_deductible);
    assert!(at_threshold.exceeds_threshold);
    assert_eq!(at_threshold.reason_code, Some("CASH_SINGLE_GE_5M_VND"));

    // Same-day/same-supplier aggregate: 2,500,000 + 2,500,000 = 5,000,000 -> flagged
    let agg_hit = evaluate_non_cash_compliance(
        CashVoucherKind::Payment,
        money(2_500_000),
        money(2_500_000),
        true,
    )
    .expect("valid evaluation");
    assert!(!agg_hit.vat_deductible);
    assert!(!agg_hit.cit_deductible);
    assert!(agg_hit.exceeds_threshold);
    assert_eq!(agg_hit.aggregated_daily_cash_vnd, money(5_000_000));
    assert_eq!(agg_hit.reason_code, Some("CASH_DAILY_AGGREGATE_GE_5M_VND"));

    // Same-day/same-supplier aggregate below 5M passes
    let agg_under = evaluate_non_cash_compliance(
        CashVoucherKind::Payment,
        money(2_999_999),
        money(2_000_000),
        true,
    )
    .expect("valid evaluation");
    assert!(agg_under.vat_deductible);
    assert!(agg_under.cit_deductible);
    assert!(!agg_under.exceeds_threshold);
    assert_eq!(agg_under.aggregated_daily_cash_vnd, money(4_999_999));
    assert_eq!(agg_under.reason_code, None);

    // Without supplier tax code, prior total is not aggregated
    let no_mst = evaluate_non_cash_compliance(
        CashVoucherKind::Payment,
        money(2_500_000),
        money(2_500_000),
        false,
    )
    .expect("valid evaluation");
    assert!(no_mst.vat_deductible);
    assert!(no_mst.cit_deductible);
    assert!(!no_mst.exceeds_threshold);
    assert_eq!(no_mst.reason_code, None);
}

#[test]
fn br_cash_002_inflows_and_bank_outflows_are_exempt() {
    for kind in [
        CashVoucherKind::Receipt,
        CashVoucherKind::CreditAdvice,
        CashVoucherKind::DebitAdvice,
    ] {
        let res = evaluate_non_cash_compliance(kind, money(50_000_000), money(10_000_000), true)
            .expect("valid evaluation");
        assert!(res.vat_deductible);
        assert!(res.cit_deductible);
        assert!(!res.exceeds_threshold);
        assert_eq!(res.aggregated_daily_cash_vnd, Money::ZERO);
        assert_eq!(res.reason_code, None);
    }

    assert_eq!(
        evaluate_non_cash_compliance(CashVoucherKind::Payment, money(-1), Money::ZERO, false),
        Err(AccountingError::NegativeAmount)
    );
}

#[test]
fn br_cash_002_deferred_payment_overdue_nd144() {
    assert_eq!(
        evaluate_deferred_overdue(money(5_000_000), "2027-07-15", "2027-07-16", false),
        Ok(DeferredPaymentStatus::AdjustmentRequiredVatReduction)
    );
    assert_eq!(
        evaluate_deferred_overdue(money(5_000_000), "2027-07-15", "2027-07-15", false),
        Ok(DeferredPaymentStatus::Compliant)
    );
    assert_eq!(
        evaluate_deferred_overdue(money(5_000_000), "2027-07-15", "2027-07-20", true),
        Ok(DeferredPaymentStatus::Compliant)
    );
    assert_eq!(
        evaluate_deferred_overdue(money(4_999_999), "2027-07-15", "2027-07-20", false),
        Ok(DeferredPaymentStatus::Compliant)
    );
    assert_eq!(
        evaluate_deferred_overdue(money(5_000_000), "bad-date", "2027-07-20", false),
        Err(AccountingError::InvalidAmount)
    );
}
