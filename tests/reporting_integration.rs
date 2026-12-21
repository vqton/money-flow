//! Live PostgreSQL integration tests for Wave 10.4.2 reporting endpoints.
//! Run with: `cargo test --test reporting_integration -- --ignored --nocapture`

use accounting::{
    config::AppConfig,
    configure_routes,
    firm::{
        auth::hash_password,
        db::{connect_control_pool, run_control_migrations},
    },
};
use actix_web::{App, http::StatusCode, test, web};
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn reporting_endpoints_reconcile_ar_ap_vat_and_statements() {
    let cfg = AppConfig::from_env();
    let control_pool = connect_control_pool(&cfg)
        .await
        .expect("connect accounting_control");
    run_control_migrations(&control_pool)
        .await
        .expect("run control migrations");

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(control_pool.clone()))
            .app_data(web::Data::new(cfg.clone()))
            .configure(configure_routes),
    )
    .await;

    // 1. Unauthenticated access must return 401 for all reporting routes
    for uri in [
        "/api/v1/treasury/ar-ap/summary",
        "/api/v1/treasury/ar-ap/reconciliation",
        "/api/v1/tax/vat-summary?period_code=2026-12",
        "/api/v1/reports/income-statement?period_code=2026-12",
        "/api/v1/reports/balance-sheet?as_of=2026-12-31",
    ] {
        let req = test::TestRequest::get().uri(uri).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(
            resp.status(),
            StatusCode::UNAUTHORIZED,
            "expected 401 for {uri}"
        );
    }

    // 2. Seed owner & synthetic active client DB
    let pw_hash = hash_password("admin123").expect("hash password");
    sqlx::query(
        "INSERT INTO provider_users (username, password_hash, full_name)
         VALUES ($1, $2, $3)
         ON CONFLICT (username) DO NOTHING",
    )
    .bind("owner")
    .bind(&pw_hash)
    .bind("Firm Owner")
    .execute(&control_pool)
    .await
    .expect("seed owner");

    let mst = "0300000088";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC REPORTING TEST CO")
    .bind(&db_name)
    .execute(&control_pool)
    .await
    .expect("seed client");

    let admin_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect("postgres://dev:123456@127.0.0.1:5432/postgres")
        .await
        .expect("connect admin db");
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pg_database WHERE datname = $1)")
            .bind(&db_name)
            .fetch_one(&admin_pool)
            .await
            .expect("check client db");
    if !exists {
        sqlx::query(&format!(r#"CREATE DATABASE "{db_name}" ENCODING 'UTF8'"#))
            .execute(&admin_pool)
            .await
            .expect("create client db");
    }

    let client_url = format!("postgres://dev:123456@127.0.0.1:5432/{db_name}");
    let client_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&client_url)
        .await
        .expect("connect client db");
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .expect("run client migrations");

    // Clean synthetic markers for idempotent repeated runs
    sqlx::query("DELETE FROM ar_ap_ledger WHERE company_id = $1")
        .bind(mst)
        .execute(&client_pool)
        .await
        .expect("clean ar_ap_ledger");
    sqlx::query("DELETE FROM voucher_lines WHERE company_id = $1")
        .bind(mst)
        .execute(&client_pool)
        .await
        .expect("clean voucher_lines");
    sqlx::query("DELETE FROM vouchers WHERE company_id = $1")
        .bind(mst)
        .execute(&client_pool)
        .await
        .expect("clean vouchers");
    sqlx::query("DELETE FROM customers WHERE company_id = $1")
        .bind(mst)
        .execute(&client_pool)
        .await
        .expect("clean customers");

    let cust_id: i64 = sqlx::query_scalar(
        "INSERT INTO customers (company_id, code, name, tax_code)
         VALUES ($1, 'KH001', 'Cty Test A', '0311112222') RETURNING id",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .expect("insert customer");

    let voucher_id: i64 = sqlx::query_scalar(
        "INSERT INTO vouchers (company_id, voucher_number, posting_date, period_code, description, status, idempotency_key, created_by)
         VALUES ($1, 'PT-00001', '2026-12-15', '2026-12', 'Test sale AR + VAT', 'POSTED', 'rep-test-001', 1) RETURNING id",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .expect("insert voucher");

    // Dr 131: 11,000,000 / Cr 511: 10,000,000 / Cr 3331: 1,000,000
    for (line_no, acct, debit, credit) in [
        (1, "131", "11000000.0000", "0.0000"),
        (2, "511", "0.0000", "10000000.0000"),
        (3, "3331", "0.0000", "1000000.0000"),
    ] {
        sqlx::query(
            "INSERT INTO voucher_lines (voucher_id, company_id, line_no, account_code, debit, credit)
             VALUES ($1, $2, $3, $4, $5::numeric, $6::numeric)",
        )
        .bind(voucher_id)
        .bind(mst)
        .bind(line_no)
        .bind(acct)
        .bind(debit)
        .bind(credit)
        .execute(&client_pool)
        .await
        .expect("insert voucher line");
    }

    sqlx::query(
        "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
         VALUES ($1, 'CUSTOMER', $2, $3, '2026-12-15', 11000000.0000, 'INCREASE')",
    )
    .bind(mst)
    .bind(cust_id)
    .bind(voucher_id)
    .execute(&client_pool)
    .await
    .expect("insert ar_ap_ledger");

    // 3. Login & switch to synthetic client
    let login_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": "owner", "password": "admin123" }))
            .to_request(),
    )
    .await;
    assert_eq!(login_resp.status(), StatusCode::OK);
    let cookie = login_resp
        .response()
        .cookies()
        .next()
        .expect("session cookie")
        .into_owned();

    let switch_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/firm/clients/{mst}/switch"))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(switch_resp.status(), StatusCode::OK);

    // 4. Verify AR/AP summary & reconciliation
    let ar_ap: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/treasury/ar-ap/summary")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(ar_ap["ar_reconciled"], json!(true));
    assert_eq!(ar_ap["ar_subledger_total"], json!("11000000.0000"));
    assert_eq!(ar_ap["ar_gl_balance"], json!("11000000.0000"));
    assert_eq!(ar_ap["ar"][0]["code"], json!("KH001"));

    // 5. Verify VAT summary
    let vat: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/tax/vat-summary?period_code=2026-12")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(vat["output_vat"], json!("1000000.0000"));
    assert_eq!(vat["input_vat"], json!("0"));
    assert_eq!(vat["net_vat_payable"], json!("1000000.0000"));

    // 6. Verify Income Statement
    let is_dto: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/income-statement?period_code=2026-12")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(is_dto["revenue"], json!("10000000.0000"));
    assert_eq!(is_dto["net_profit"], json!("10000000.0000"));

    // 7. Verify Balance Sheet (unclosed P&L means BS is not balanced until closing transfer)
    let bs: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/balance-sheet?as_of=2026-12-31")
            .cookie(cookie)
            .to_request(),
    )
    .await;
    assert_eq!(bs["total_assets"], json!("11000000.0000"));
    assert_eq!(bs["total_liabilities"], json!("1000000.0000"));
}
