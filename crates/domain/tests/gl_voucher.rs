use domain::gl::{VoucherLine, VoucherStatus, validate_voucher};
use domain::{AccountingError, Money};
use rust_decimal::Decimal;

fn money(v: i64) -> Money {
    Money::from_decimal(Decimal::new(v, 0))
}

#[test]
fn valid_balanced_voucher_passes() {
    let lines = vec![
        VoucherLine::new("1111", money(1_000_000), Money::ZERO),
        VoucherLine::new("5111", Money::ZERO, money(1_000_000)),
    ];
    let total = validate_voucher(&lines).expect("balanced");
    assert_eq!(total, money(1_000_000));
}

#[test]
fn rejects_double_entry_invariant_violations() {
    // TooFewLines (< 2)
    assert_eq!(
        validate_voucher(&[VoucherLine::new("1111", money(100), Money::ZERO)]),
        Err(AccountingError::TooFewLines)
    );

    // NegativeAmount
    assert_eq!(
        validate_voucher(&[
            VoucherLine::new("1111", money(-10), Money::ZERO),
            VoucherLine::new("5111", Money::ZERO, money(-10)),
        ]),
        Err(AccountingError::NegativeAmount)
    );

    // DualSide
    assert_eq!(
        validate_voucher(&[
            VoucherLine::new("1111", money(100), money(100)),
            VoucherLine::new("5111", Money::ZERO, money(100)),
        ]),
        Err(AccountingError::DualSide)
    );

    // ZeroLine
    assert_eq!(
        validate_voucher(&[
            VoucherLine::new("1111", Money::ZERO, Money::ZERO),
            VoucherLine::new("5111", money(100), money(0)),
        ]),
        Err(AccountingError::ZeroLine)
    );

    // EmptyAccount
    assert_eq!(
        validate_voucher(&[
            VoucherLine::new("   ", money(100), Money::ZERO),
            VoucherLine::new("5111", Money::ZERO, money(100)),
        ]),
        Err(AccountingError::EmptyAccount)
    );

    // Unbalanced
    assert_eq!(
        validate_voucher(&[
            VoucherLine::new("1111", money(100), Money::ZERO),
            VoucherLine::new("5111", Money::ZERO, money(90)),
        ]),
        Err(AccountingError::Unbalanced)
    );
}

#[test]
fn voucher_status_transitions_enforce_non_destructive_lifecycle() {
    let draft = VoucherStatus::Draft;
    let posted = draft.post("PKT-202707-0001".to_owned()).expect("post");
    let voided = posted.void("duplicate entry").expect("void");
    assert_eq!(
        voided.clone().void("again"),
        Err(AccountingError::AlreadyVoided)
    );

    let posted2 = VoucherStatus::Draft
        .post("PKT-202707-0002".to_owned())
        .expect("post");
    assert_eq!(
        posted2.void("   "),
        Err(AccountingError::VoidMetadataMissing)
    );
}
