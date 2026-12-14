use domain::mig::{OpeningBalanceLine, validate_opening_cutover};
use domain::money::Money;
use rust_decimal::Decimal;

#[test]
fn mig_opening_cutover_enforces_zero_vnd_tie_out() {
    let balanced = vec![
        OpeningBalanceLine {
            account_code: "1111".into(),
            debit: Money::from_decimal(Decimal::from(50_000_000)),
            credit: Money::from_decimal(Decimal::ZERO),
        },
        OpeningBalanceLine {
            account_code: "4111".into(),
            debit: Money::from_decimal(Decimal::ZERO),
            credit: Money::from_decimal(Decimal::from(50_000_000)),
        },
    ];
    let total = validate_opening_cutover(&balanced).expect("balanced");
    assert_eq!(total.as_decimal(), Decimal::from(50_000_000));

    let unbalanced = vec![
        OpeningBalanceLine {
            account_code: "1111".into(),
            debit: Money::from_decimal(Decimal::from(50_000_000)),
            credit: Money::from_decimal(Decimal::ZERO),
        },
        OpeningBalanceLine {
            account_code: "4111".into(),
            debit: Money::from_decimal(Decimal::ZERO),
            credit: Money::from_decimal(Decimal::from(49_999_999)),
        },
    ];
    assert!(validate_opening_cutover(&unbalanced).is_err());
}
