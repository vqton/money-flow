use store_sqlite::connection::{SqliteConfig, open_connection};
use store_sqlite::migrate::{CLIENT_MIGRATIONS, run_migrations};

#[test]
fn db_triggers_enforce_posted_and_voided_immutability_and_period_lock() {
    let tmp = testkit::temp_db().expect("temp db");
    let mut conn = open_connection(&tmp.path, &SqliteConfig::default()).expect("open");
    run_migrations(&mut conn, &CLIENT_MIGRATIONS).expect("migrations");

    // Seed an open period and a closed period
    conn.execute_batch(
        "INSERT INTO accounting_periods (company_id, year, month, is_closed) VALUES ('c1', 2026, 1, 0);
         INSERT INTO accounting_periods (company_id, year, month, is_closed) VALUES ('c1', 2025, 12, 1);",
    )
    .expect("seed periods");

    // Insert a POSTED voucher in open period
    conn.execute(
        "INSERT INTO vouchers (
            id, company_id, voucher_type, voucher_number, period_year, period_month,
            posting_date, description, status, intercompany, maker_id, created_at, posted_at
        ) VALUES (
            'v1', 'c1', 'JV', 'JV-202601-0001', 2026, 1,
            '2026-01-15', 'test', 'POSTED', 0, 'u1', '2026-01-15T00:00:00Z', '2026-01-15T00:00:00Z'
        )",
        [],
    )
    .expect("insert posted voucher");

    conn.execute(
        "INSERT INTO voucher_lines (
            voucher_id, company_id, line_no, account_code, currency_code,
            orig_amount, fx_rate, debit, credit
        ) VALUES ('v1', 'c1', 1, '111', 'VND', '100', '1', '100', '0')",
        [],
    )
    .expect("insert voucher line");

    // 1. Updating a voucher_line of a POSTED voucher must fail
    let res = conn.execute(
        "UPDATE voucher_lines SET debit = '200' WHERE voucher_id = 'v1'",
        [],
    );
    assert!(
        res.is_err(),
        "updating voucher_line of POSTED voucher must fail"
    );

    // 2. Updating immutable fields on a POSTED voucher (e.g. description) without voiding must fail
    let res = conn.execute(
        "UPDATE vouchers SET description = 'tampered' WHERE id = 'v1'",
        [],
    );
    assert!(res.is_err(), "tampering with POSTED voucher must fail");

    // 3. Voiding a POSTED voucher in an open period succeeds
    conn.execute(
        "UPDATE vouchers SET status = 'VOIDED', voided_by = 'u2', void_reason = 'err', voided_at = '2026-01-16T00:00:00Z' WHERE id = 'v1'",
        [],
    )
    .expect("voiding POSTED voucher in open period should succeed");

    // 4. Updating a VOIDED voucher must fail
    let res = conn.execute(
        "UPDATE vouchers SET void_reason = 'changed' WHERE id = 'v1'",
        [],
    );
    assert!(res.is_err(), "updating VOIDED voucher must fail");

    // 5. Inserting a POSTED voucher into a closed period must fail
    let res = conn.execute(
        "INSERT INTO vouchers (
            id, company_id, voucher_type, voucher_number, period_year, period_month,
            posting_date, description, status, intercompany, maker_id, created_at, posted_at
        ) VALUES (
            'v2', 'c1', 'JV', 'JV-202512-0001', 2025, 12,
            '2025-12-15', 'closed', 'POSTED', 0, 'u1', '2025-12-15T00:00:00Z', '2025-12-15T00:00:00Z'
        )",
        [],
    );
    assert!(
        res.is_err(),
        "posting into closed period must fail at DB level"
    );
}
