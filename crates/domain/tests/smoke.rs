use domain::{AccountingError, Money};
use rust_decimal::Decimal;

#[test]
fn money_uses_exact_decimal_and_rejects_non_decimal_text() {
    let exact = Money::parse_exact("1250000.50").expect("valid decimal");
    assert_eq!(exact.as_decimal(), Decimal::new(125_000_050, 2));
    assert_eq!(
        Money::parse_exact("1.25e4"),
        Err(AccountingError::InvalidAmount)
    );
    assert_eq!(
        Money::parse_exact("NaN"),
        Err(AccountingError::InvalidAmount)
    );
    assert!(Money::from_decimal(Decimal::new(-1, 0)).is_negative());
    assert_eq!(
        Money::from_decimal(Decimal::MAX).checked_add(Money::from_decimal(Decimal::ONE)),
        Err(AccountingError::ArithmeticOverflow)
    );
    assert_eq!(
        Money::from_decimal(Decimal::MIN).checked_sub(Money::from_decimal(Decimal::ONE)),
        Err(AccountingError::ArithmeticOverflow)
    );
}

#[test]
fn accounting_error_display_strings_are_clear() {
    assert_eq!(
        AccountingError::TooFewLines.to_string(),
        "voucher must contain at least 2 lines"
    );
    assert_eq!(
        AccountingError::PeriodClosed("2027-07".to_owned()).to_string(),
        "accounting period 2027-07 is closed"
    );
    assert_eq!(
        AccountingError::TenantMismatch.to_string(),
        "tenant mismatch"
    );
}
