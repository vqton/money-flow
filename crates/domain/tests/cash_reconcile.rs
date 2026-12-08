use domain::cash::{
    MatchConfidence, StatementCandidate, StatementMatch, VoucherMatchCandidate,
    auto_match_statements,
};
use domain::{BankStatementLineId, CashVoucherId, Money};
use rust_decimal::Decimal;
use uuid::Uuid;

fn money(v: i64) -> Money {
    Money::from_decimal(Decimal::new(v, 0))
}

fn line_id(n: u128) -> BankStatementLineId {
    BankStatementLineId(Uuid::from_u128(n))
}

fn voucher_id(n: u128) -> CashVoucherId {
    CashVoucherId(Uuid::from_u128(1000 + n))
}

#[test]
fn br_cash_003_matches_exact_ref_and_unique_amount_date() {
    let l1 = StatementCandidate {
        statement_line_id: line_id(1),
        tx_date: "2027-07-15".to_owned(),
        amount: money(11_000_000),
        is_credit: false,
        reference: Some("  UNC-001 ".to_owned()),
    };
    let l2 = StatementCandidate {
        statement_line_id: line_id(2),
        tx_date: "2027-07-16".to_owned(),
        amount: money(5_500_000),
        is_credit: true,
        reference: None,
    };

    let v1 = VoucherMatchCandidate {
        cash_voucher_id: voucher_id(1),
        posting_date: "2027-07-15".to_owned(),
        amount_vnd: money(11_000_000),
        is_credit: false,
        reference: Some("UNC-001".to_owned()),
    };
    let v2 = VoucherMatchCandidate {
        cash_voucher_id: voucher_id(2),
        posting_date: "2027-07-16".to_owned(),
        amount_vnd: money(5_500_000),
        is_credit: true,
        reference: Some("INTERNAL-REF".to_owned()),
    };

    let matches = auto_match_statements(&[l2.clone(), l1.clone()], &[v2.clone(), v1.clone()]);
    assert_eq!(
        matches,
        vec![
            StatementMatch {
                statement_line_id: line_id(1),
                cash_voucher_id: voucher_id(1),
                confidence: MatchConfidence::ExactWithRef,
            },
            StatementMatch {
                statement_line_id: line_id(2),
                cash_voucher_id: voucher_id(2),
                confidence: MatchConfidence::ExactAmountAndDate,
            },
        ]
    );
}

#[test]
fn br_cash_003_skips_ambiguous_pass2_and_resolves_after_pass1() {
    // Two identical-amount, identical-date lines & vouchers with NO refs -> must skip (ambiguous)
    let amb_lines = vec![
        StatementCandidate {
            statement_line_id: line_id(10),
            tx_date: "2027-07-20".to_owned(),
            amount: money(10_000_000),
            is_credit: false,
            reference: None,
        },
        StatementCandidate {
            statement_line_id: line_id(11),
            tx_date: "2027-07-20".to_owned(),
            amount: money(10_000_000),
            is_credit: false,
            reference: Some("   ".to_owned()),
        },
    ];
    let amb_vouchers = vec![
        VoucherMatchCandidate {
            cash_voucher_id: voucher_id(10),
            posting_date: "2027-07-20".to_owned(),
            amount_vnd: money(10_000_000),
            is_credit: false,
            reference: None,
        },
        VoucherMatchCandidate {
            cash_voucher_id: voucher_id(11),
            posting_date: "2027-07-20".to_owned(),
            amount_vnd: money(10_000_000),
            is_credit: false,
            reference: None,
        },
    ];
    assert!(auto_match_statements(&amb_lines, &amb_vouchers).is_empty());

    // Pass 1 resolves one pair by reference, making the remaining pair 1-to-1 unambiguous in Pass 2
    let mut disamb_lines = amb_lines;
    disamb_lines[0].reference = Some("INV-99".to_owned());
    let mut disamb_vouchers = amb_vouchers;
    disamb_vouchers[1].reference = Some("INV-99".to_owned());

    let matches = auto_match_statements(&disamb_lines, &disamb_vouchers);
    assert_eq!(
        matches,
        vec![
            StatementMatch {
                statement_line_id: line_id(10),
                cash_voucher_id: voucher_id(11),
                confidence: MatchConfidence::ExactWithRef,
            },
            StatementMatch {
                statement_line_id: line_id(11),
                cash_voucher_id: voucher_id(10),
                confidence: MatchConfidence::ExactAmountAndDate,
            },
        ]
    );
}

#[test]
fn br_cash_003_never_matches_across_direction_date_or_amount() {
    let line = StatementCandidate {
        statement_line_id: line_id(20),
        tx_date: "2027-07-25".to_owned(),
        amount: money(4_000_000),
        is_credit: true,
        reference: Some("SAME-REF".to_owned()),
    };
    let wrong_side = VoucherMatchCandidate {
        cash_voucher_id: voucher_id(20),
        posting_date: "2027-07-25".to_owned(),
        amount_vnd: money(4_000_000),
        is_credit: false,
        reference: Some("SAME-REF".to_owned()),
    };
    let wrong_date = VoucherMatchCandidate {
        cash_voucher_id: voucher_id(21),
        posting_date: "2027-07-26".to_owned(),
        amount_vnd: money(4_000_000),
        is_credit: true,
        reference: Some("SAME-REF".to_owned()),
    };
    let wrong_amount = VoucherMatchCandidate {
        cash_voucher_id: voucher_id(22),
        posting_date: "2027-07-25".to_owned(),
        amount_vnd: money(4_000_001),
        is_credit: true,
        reference: Some("SAME-REF".to_owned()),
    };

    assert!(auto_match_statements(&[line], &[wrong_side, wrong_date, wrong_amount]).is_empty());
}
