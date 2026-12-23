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
    sqlx::query(&format!(
        r#"DROP DATABASE IF EXISTS "{db_name}" WITH (FORCE)"#
    ))
    .execute(&admin_pool)
    .await
    .expect("drop synthetic client db");
    sqlx::query(&format!(r#"CREATE DATABASE "{db_name}" ENCODING 'UTF8'"#))
        .execute(&admin_pool)
        .await
        .expect("create synthetic client db");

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

    // 7. Verify Balance Sheet (includes unclosed P&L in 421 so BS is balanced)
    let bs: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/balance-sheet?as_of=2026-12-31")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(bs["total_assets"], json!("11000000.0000"));
    assert_eq!(bs["total_liabilities"], json!("1000000.0000"));
    assert_eq!(bs["is_balanced"], json!(true));
    assert!(bs["lines"].as_array().unwrap().len() >= 20);
    assert!(is_dto["prior_period"].is_object());

    // 8. Chặn 1: 401 checks + Opening Balances + General Ledger + B 01-DN non-netting + B 03-DN + B 09-DN
    for ep in [
        "/api/v1/accounting/opening-balances",
        "/api/v1/accounting/general-ledger?from_date=2026-12-01&to_date=2026-12-31",
        "/api/v1/reports/cash-flow?from_date=2026-12-01&to_date=2026-12-31",
        "/api/v1/reports/financial-notes?as_of=2026-12-31&period_code=2026-12",
    ] {
        assert_eq!(
            test::call_service(&app, test::TestRequest::get().uri(ep).to_request())
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
    }

    // Seed COA and open 2026-12 period before posting opening balances & receipts via HTTP
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/accounts/seed")
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );
    sqlx::query(
        "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
         VALUES ($1, '2026-12', '2026-12-01', '2026-12-31', FALSE) ON CONFLICT DO NOTHING",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    // Unbalanced opening balances -> 422
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/opening-balances")
                .cookie(cookie.clone())
                .set_json(json!({
                    "posting_date": "2026-12-01",
                    "rows": [
                        { "code": "1111", "debit": "500000", "credit": "0" },
                        { "code": "4111", "debit": "0", "credit": "400000" }
                    ]
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Balanced opening balances -> 201 -> 200 idempotent replay
    let ob_payload = json!({
        "posting_date": "2026-12-01",
        "idempotency_key": "ob-2026-12",
        "rows": [
            { "code": "1111", "debit": "5000000", "credit": "0" },
            { "code": "4111", "debit": "0", "credit": "5000000" }
        ]
    });
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/opening-balances")
                .cookie(cookie.clone())
                .set_json(ob_payload.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/opening-balances")
                .cookie(cookie.clone())
                .set_json(ob_payload)
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );
    let ob_get: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/opening-balances")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(ob_get["rows"].as_array().unwrap().len(), 2);

    // Customer 2 advance (Cr 131 = 2,000,000) -> B 01-DN must NOT net against Customer 1 (Dr 131 = 11,000,000)
    let cust2: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/customers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "KH002", "name": "Khach ung truoc" }))
            .to_request(),
    )
    .await;
    let cust2_id = cust2["id"].as_i64().unwrap();
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/treasury/ar/receipts")
                .cookie(cookie.clone())
                .set_json(json!({
                    "customer_id": cust2_id,
                    "posting_date": "2026-12-15",
                    "amount": "2000000",
                    "cash_account_code": "1111",
                    "description": "Khach hang ung truoc",
                    "idempotency_key": "adv-kh002"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    let bs2: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/balance-sheet?as_of=2026-12-31")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(bs2["is_balanced"], json!(true));
    let bs_lines = bs2["lines"].as_array().unwrap();
    let find_line = |c: &str| bs_lines.iter().find(|l| l["code"] == c).unwrap();
    assert_eq!(find_line("131")["closing_amount"], json!("11000000.0000"));
    assert_eq!(find_line("312")["closing_amount"], json!("2000000.0000"));
    assert_eq!(find_line("110")["opening_amount"], json!("5000000.0000"));
    assert_eq!(find_line("110")["closing_amount"], json!("7000000.0000"));

    // General Ledger for 1111
    let gl: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/general-ledger?account_code=1111&from_date=2026-12-01&to_date=2026-12-31")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(gl["closing_debit"], json!("7000000.0000"));
    assert_eq!(gl["entries"].as_array().unwrap().len(), 2);

    // Cash Flow B 03-DN reconciles with B 01-DN line 110
    let cf: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/cash-flow?from_date=2026-12-01&to_date=2026-12-31")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(cf["is_reconciled"], json!(true));
    assert_eq!(cf["closing_cash"], json!("7000000.0000"));
    assert_eq!(cf["operating_cash_flow"], json!("2000000.0000"));
    assert_eq!(cf["financing_cash_flow"], json!("5000000.0000"));

    // Financial Notes B 09-DN
    let notes: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/financial-notes?as_of=2026-12-31&period_code=2026-12")
            .cookie(cookie)
            .to_request(),
    )
    .await;
    assert_eq!(notes["pnl_breakdown"]["revenue"], json!("10000000.0000"));
    assert_eq!(notes["cash_breakdown"][0]["account_code"], json!("1111"));
}
