use domain::close::compute_net_profit_421;
use domain::money::Money;
use domain::practice::{OffboardingStatus, validate_offboarding_transition};
use rust_decimal::Decimal;

#[test]
fn close_911_to_421_net_profit() {
    let net = compute_net_profit_421(
        Money::from_decimal(Decimal::from(150_000_000)),
        Money::from_decimal(Decimal::from(95_000_000)),
    )
    .expect("net profit");
    assert_eq!(net.as_decimal(), Decimal::from(55_000_000));
}

#[test]
fn practice_offboarding_transitions() {
    assert!(
        validate_offboarding_transition(OffboardingStatus::Active, OffboardingStatus::Offboarding)
            .is_ok()
    );
    assert!(
        validate_offboarding_transition(
            OffboardingStatus::Offboarding,
            OffboardingStatus::Offboarded
        )
        .is_ok()
    );
    assert!(
        validate_offboarding_transition(OffboardingStatus::Active, OffboardingStatus::Offboarded)
            .is_err()
    );
}
