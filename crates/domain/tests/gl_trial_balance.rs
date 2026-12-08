use domain::Money;
use domain::gl::trial_balance::{TrialBalanceRow, compute_trial_balance};
use rust_decimal::Decimal;

fn m(v: i64) -> Money {
    Money::from_decimal(Decimal::new(v, 0))
}

#[test]
fn compute_trial_balance_aggregates_sorted_and_balances() {
    let rows = compute_trial_balance(&[
        ("5111", Money::ZERO, m(1_000_000)),
        ("1111", m(1_000_000), Money::ZERO),
        ("1111", m(500_000), Money::ZERO),
        ("5111", Money::ZERO, m(500_000)),
    ])
    .expect("trial balance");

    assert_eq!(
        rows,
        vec![
            TrialBalanceRow {
                account_code: "1111".to_owned(),
                debit_total: m(1_500_000),
                credit_total: Money::ZERO,
            },
            TrialBalanceRow {
                account_code: "5111".to_owned(),
                debit_total: Money::ZERO,
                credit_total: m(1_500_000),
            },
        ]
    );
}
