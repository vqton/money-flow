use domain::ap::{
    AgingBucket, ThreeWayMatchInput, classify_aging_bucket, validate_three_way_match,
};
use domain::ar::validate_credit_limit;
use domain::money::Money;
use rust_decimal::Decimal;

#[test]
fn ap_three_way_match_enforces_exact_match_or_chief_override() {
    let exact = ThreeWayMatchInput {
        po_qty: Decimal::from(10),
        gr_qty: Decimal::from(10),
        bill_qty: Decimal::from(10),
        po_unit_price: Money::from_decimal(Decimal::from(50_000)),
        bill_unit_price: Money::from_decimal(Decimal::from(50_000)),
    };
    assert!(validate_three_way_match(&exact, false).is_ok());

    let mismatch = ThreeWayMatchInput {
        bill_qty: Decimal::from(11),
        ..exact
    };
    assert!(validate_three_way_match(&mismatch, false).is_err());
    assert!(validate_three_way_match(&mismatch, true).is_ok());
}

#[test]
fn ap_aging_bucket_classification() {
    assert_eq!(classify_aging_bucket(0), AgingBucket::Current);
    assert_eq!(classify_aging_bucket(-5), AgingBucket::Current);
    assert_eq!(classify_aging_bucket(15), AgingBucket::Days1To30);
    assert_eq!(classify_aging_bucket(45), AgingBucket::Days31To60);
    assert_eq!(classify_aging_bucket(75), AgingBucket::Days61To90);
    assert_eq!(classify_aging_bucket(120), AgingBucket::DaysOver90);
}

#[test]
fn ar_credit_limit_enforced_unless_chief_override() {
    let limit = Money::from_decimal(Decimal::from(10_000_000));
    let outstanding = Money::from_decimal(Decimal::from(8_000_000));
    let within = Money::from_decimal(Decimal::from(2_000_000));
    let over = Money::from_decimal(Decimal::from(2_000_001));

    assert!(validate_credit_limit(limit, outstanding, within, false).is_ok());
    assert!(validate_credit_limit(limit, outstanding, over, false).is_err());
    assert!(validate_credit_limit(limit, outstanding, over, true).is_ok());
    assert!(
        validate_credit_limit(Money::from_decimal(Decimal::ZERO), outstanding, over, false).is_ok()
    );
}
