use domain::AccountingError;
use domain::gl::account::{Account, AccountingRegime, NormalBalance};
use domain::gl::period::AccountingPeriod;

#[test]
fn period_close_reopen_and_post_guard() {
    let open = AccountingPeriod::open(2027, 7).expect("valid month");
    assert!(open.ensure_open().is_ok());

    let closed = open.close().expect("close");
    assert_eq!(
        closed.ensure_open(),
        Err(AccountingError::PeriodClosed("2027-07".to_owned()))
    );
    assert_eq!(
        closed.clone().close(),
        Err(AccountingError::PeriodStateUnchanged)
    );
    assert_eq!(
        closed.clone().reopen("   "),
        Err(AccountingError::VoidMetadataMissing)
    );
    let reopened = closed.reopen("adjusting entry").expect("reopen");
    assert!(reopened.ensure_open().is_ok());
}

#[test]
fn custom_account_under_tt99_requires_policy_doc_ref() {
    // Standard account without policy_doc_ref -> OK
    let std_acc = Account::new(
        "1111",
        "Tiền Việt Nam",
        NormalBalance::Debit,
        AccountingRegime::Tt99_2025,
        false,
        None,
    );
    assert!(std_acc.is_ok());

    // Custom account under TT 99/2025 without policy_doc_ref -> Err
    let custom_missing = Account::new(
        "111199",
        "Tiền mặt chi tiết",
        NormalBalance::Debit,
        AccountingRegime::Tt99_2025,
        true,
        None,
    );
    assert_eq!(custom_missing, Err(AccountingError::VoidMetadataMissing));

    // Custom account with policy_doc_ref -> OK
    let custom_ok = Account::new(
        "111199",
        "Tiền mặt chi tiết",
        NormalBalance::Debit,
        AccountingRegime::Tt99_2025,
        true,
        Some("policy-2027-01.pdf".to_owned()),
    );
    assert!(custom_ok.is_ok());
}
