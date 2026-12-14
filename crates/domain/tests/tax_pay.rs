use domain::money::Money;
use domain::pay::{compute_insurance, compute_pit};
use domain::tax::{CitTier, compute_cit, vat_rate_for_date};
use rust_decimal::Decimal;

#[test]
fn tax_vat_transition_and_cit_tiers() {
    assert_eq!(vat_rate_for_date("2026-12-31", true), Decimal::new(8, 2));
    assert_eq!(vat_rate_for_date("2027-01-01", true), Decimal::new(10, 2));
    assert_eq!(
        compute_cit(
            Money::from_decimal(Decimal::from(100_000_000)),
            CitTier::Micro15
        )
        .expect("cit")
        .as_decimal(),
        Decimal::from(15_000_000)
    );
}

#[test]
fn pay_insurance_and_progressive_pit() {
    let ins = compute_insurance(Money::from_decimal(Decimal::from(20_000_000))).expect("ins");
    assert_eq!(ins.employee_10_5.as_decimal(), Decimal::from(2_100_000));
    assert_eq!(ins.employer_21_5.as_decimal(), Decimal::from(4_300_000));

    // 10M taxable: 5M*5% (250k) + 5M*10% (500k) = 750k
    let pit = compute_pit(Money::from_decimal(Decimal::from(10_000_000))).expect("pit");
    assert_eq!(pit.as_decimal(), Decimal::from(750_000));
}
