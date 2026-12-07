use domain::auth::{Role, VoucherOp, requires_chief_approval, validate_maker_checker};
use domain::{AccountingError, Money, UserId};
use rust_decimal::Decimal;
use uuid::Uuid;

#[test]
fn sod_approval_threshold_matrix() {
    let small = Money::from_decimal(Decimal::new(1_000_000, 0));
    let at_cap = Money::from_decimal(Decimal::new(50_000_000, 0));
    let threshold = Some(at_cap);

    // NULL threshold (Option A at Go-Live): all POST and VOID require ChiefAccountant
    assert!(requires_chief_approval(small, VoucherOp::Post, None));
    assert!(requires_chief_approval(small, VoucherOp::Void, None));

    // 50M threshold (Option B): <50M POST allowed for ClientAccountant; >=50M POST and all VOID require Chief
    assert!(!requires_chief_approval(small, VoucherOp::Post, threshold));
    assert!(requires_chief_approval(at_cap, VoucherOp::Post, threshold));
    assert!(requires_chief_approval(small, VoucherOp::Void, threshold));
}

#[test]
fn maker_checker_blocks_same_user() {
    let u1 = UserId(Uuid::new_v4());
    let u2 = UserId(Uuid::new_v4());
    assert_eq!(
        validate_maker_checker(u1, u1),
        Err(AccountingError::TenantMismatch)
    );
    assert_eq!(validate_maker_checker(u1, u2), Ok(()));
}

#[test]
fn role_permissions_enforce_gl_sod() {
    assert!(!Role::SystemAdmin.can_create_draft());
    assert!(!Role::FirmOwner.can_create_draft());
    assert!(!Role::Auditor.can_create_draft());

    assert!(Role::JuniorDataEntry.can_create_draft());
    assert!(!Role::JuniorDataEntry.can_post(false));

    assert!(Role::ClientAccountant.can_post(false));
    assert!(!Role::ClientAccountant.can_post(true));
    assert!(!Role::ClientAccountant.can_void());

    assert!(Role::ChiefAccountant.can_post(true));
    assert!(Role::ChiefAccountant.can_void());
    assert!(Role::ChiefAccountant.can_close_period());
}
