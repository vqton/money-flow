//! Live PostgreSQL integration tests for Wave 10.12 Month-end Readiness, Reconciliation & Period Closing.
//! Run with: `cargo test --test period_closing_integration -- --ignored --nocapture`

use accounting::{
    config::AppConfig,
    configure_routes,
    firm::{
        auth::hash_password,
        db::{connect_control_pool, run_control_migrations},
    },
};
use actix_web::{App, http::StatusCode, test, web};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;

async fn setup_isolated_client(control_pool: &sqlx::PgPool, mst: &str, name: &str) -> sqlx::PgPool {
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind(name)
    .bind(&db_name)
    .execute(control_pool)
    .await
    .expect("seed client");

    let admin_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect("postgres://dev:123456@127.0.0.1:5432/postgres")
        .await
        .expect("connect admin");
    sqlx::query(&format!(
        r#"DROP DATABASE IF EXISTS "{db_name}" WITH (FORCE)"#
    ))
    .execute(&admin_pool)
    .await
    .expect("drop old client db");
    sqlx::query(&format!(r#"CREATE DATABASE "{db_name}" ENCODING 'UTF8'"#))
        .execute(&admin_pool)
        .await
        .expect("create client db");

    let client_url = format!("postgres://dev:123456@127.0.0.1:5432/{db_name}");
    let client_pool = PgPoolOptions::new()
        .max_connections(8)
        .connect(&client_url)
        .await
        .expect("connect client db");
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .expect("run migrations");

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, $2, 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .bind(name)
    .execute(&client_pool)
    .await
    .unwrap();

    for (code, acc_name, nb) in accounting::accounting_core::foundation::default_coa_seed() {
        sqlx::query(
            "INSERT INTO chart_of_accounts (company_id, account_code, name_vi, normal_balance, is_active)
             VALUES ($1, $2, $3, $4, TRUE) ON CONFLICT DO NOTHING",
        )
        .bind(mst)
        .bind(code)
        .bind(acc_name)
        .bind(nb)
        .execute(&client_pool)
        .await
        .unwrap();
    }

    client_pool
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn wave_10_12_period_closing_readiness_and_isolation() {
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

    let pw_hash = hash_password("admin123").expect("hash password");
    sqlx::query(
        "INSERT INTO provider_users (username, password_hash, full_name)
         VALUES ($1, $2, $3) ON CONFLICT (username) DO NOTHING",
    )
    .bind("owner")
    .bind(&pw_hash)
    .bind("Firm Owner")
    .execute(&control_pool)
    .await
    .expect("seed owner");

    let mst_a = "0300000121";
    let mst_b = "0300000122";
    let pool_a = setup_isolated_client(&control_pool, mst_a, "SYNTHETIC WAVE 10.12 CO A").await;
    let pool_b = setup_isolated_client(&control_pool, mst_b, "SYNTHETIC WAVE 10.12 CO B").await;

    for (pcode, sdate, edate) in [
        ("2026-01", "2026-01-01", "2026-01-31"),
        ("2026-02", "2026-02-01", "2026-02-28"),
        ("2026-03", "2026-03-01", "2026-03-31"),
    ] {
        sqlx::query(
            "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
             VALUES ($1, $2, $3::date, $4::date, FALSE)",
        )
        .bind(mst_a)
        .bind(pcode)
        .bind(sdate)
        .bind(edate)
        .execute(&pool_a)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
         VALUES ($1, '2026-99', '2026-12-01', '2026-12-31', FALSE)",
    )
    .bind(mst_b)
    .execute(&pool_b)
    .await
    .unwrap();

    let login_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": "owner", "password": "admin123" }))
            .to_request(),
    )
    .await;
    let cookie = login_res.response().cookies().next().unwrap().into_owned();
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/firm/clients/{mst_a}/switch"))
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

    // Scenario M (Tenant Isolation): Client A cannot inspect or close Client B's period 2026-99
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/v1/accounting/periods/2026-99/health-check")
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/periods/2026-99/close")
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::NOT_FOUND
    );

    // Scenario G & H: Empty period 2026-01 has WARNING (not blocking) and NOT_AVAILABLE bank check
    let hc_empty: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/periods/2026-01/health-check")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(hc_empty["overall_readiness"], json!("READY_TO_CLOSE"));
    assert_eq!(hc_empty["blocking_count"], json!(0));
    assert!(hc_empty["warning_count"].as_u64().unwrap() >= 1);
    assert_eq!(hc_empty["unavailable_count"], json!(1));

    // Setup trading entities for 2026-01
    let sup: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/suppliers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "SUP-12", "name": "Supplier 12" }))
            .to_request(),
    )
    .await;
    let sup_id = sup["id"].as_i64().unwrap();
    let cust: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/customers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "CUST-12", "name": "Customer 12" }))
            .to_request(),
    )
    .await;
    let cust_id = cust["id"].as_i64().unwrap();
    let wh: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "WH-12", "name": "Warehouse 12" }))
            .to_request(),
    )
    .await;
    let wh_id = wh["id"].as_i64().unwrap();
    let item: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "SKU-12", "name": "Item 12", "uom": "PCS", "gl_inventory_account": "156" }))
            .to_request(),
    )
    .await;
    let item_id = item["id"].as_i64().unwrap();

    // Post purchase + sale in 2026-01 WITHOUT running recalculate-cost yet (Scenario D)
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchases")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "posting_date": "2026-01-10",
                    "qty": "10",
                    "unit_cost": "10000",
                    "freight_cost": "0",
                    "vat_rate": "0",
                    "description": "Jan P1",
                    "idempotency_key": "w1012-p1"
                }))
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
                .uri("/api/v1/trading/sales")
                .cookie(cookie.clone())
                .set_json(json!({
                    "customer_id": cust_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "posting_date": "2026-01-15",
                    "qty": "4",
                    "unit_price": "15000",
                    "vat_rate": "0",
                    "description": "Jan S1",
                    "idempotency_key": "w1012-s1"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // Scenario D: Health check must report BLOCKED for PERIODIC_COSTING, and close must reject 422
    let hc_cost_blocked: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/periods/2026-01/health-check")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(hc_cost_blocked["overall_readiness"], json!("BLOCKED"));
    let costing_chk = hc_cost_blocked["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["code"] == "PERIODIC_COSTING")
        .unwrap();
    assert_eq!(costing_chk["status"], json!("BLOCKED"));

    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/periods/2026-01/close")
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Resolve Scenario D by running recalculate-cost
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/recalculate-cost")
                .cookie(cookie.clone())
                .set_json(json!({ "posting_date": "2026-01-31" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

    // Wave 10.13: Run P&L closing entries (5111/632 -> 911 -> 4212), verify idempotent replay & B 01-DN / B 02-DN
    let ce1: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/periods/2026-01/closing-entries")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(ce1["replayed"], json!(false));
    assert_eq!(
        ce1["net_profit"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(20_000, 0)
    );
    let ce_replay: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/periods/2026-01/closing-entries")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert!(ce_replay["voucher"].is_null());
    assert_eq!(
        ce_replay["net_profit"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::ZERO
    );

    let bs_jan: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/balance-sheet?as_of=2026-01-31")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(bs_jan["is_balanced"], json!(true));

    let is_jan: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/income-statement?period_code=2026-01")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(
        is_jan["net_profit"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(20_000, 0)
    );

    // Scenario A & I & L & N: Now 2026-01 is READY_TO_CLOSE; concurrent close requests -> 1 succeeds, 1 rejects 422
    let hc_ready: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/periods/2026-01/health-check")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(hc_ready["overall_readiness"], json!("READY_TO_CLOSE"));
    assert_eq!(hc_ready["blocking_count"], json!(0));

    let (close_r1, close_r2) = tokio::join!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/periods/2026-01/close")
                .cookie(cookie.clone())
                .to_request(),
        ),
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/periods/2026-01/close")
                .cookie(cookie.clone())
                .to_request(),
        ),
    );
    let mut statuses = [close_r1.status(), close_r2.status()];
    statuses.sort_by_key(|s| s.as_u16());
    assert_eq!(statuses, [StatusCode::OK, StatusCode::UNPROCESSABLE_ENTITY]);

    let close_audit_cnt: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_logs
         WHERE company_id = $1 AND action = 'CLOSE_PERIOD' AND entity_id = '2026-01' AND details IS NOT NULL",
    )
    .bind(mst_a)
    .fetch_one(&pool_a)
    .await
    .unwrap();
    assert_eq!(close_audit_cnt, 1);

    // Scenario J: Prohibited mutations in closed 2026-01 are rejected (422)
    for (uri, payload) in [
        (
            "/api/v1/accounting/vouchers",
            json!({
                "posting_date": "2026-01-20",
                "description": "Closed voucher",
                "idempotency_key": "w1012-closed-v",
                "lines": [
                    { "account_code": "1111", "debit": "1000", "credit": "0" },
                    { "account_code": "411", "debit": "0", "credit": "1000" }
                ]
            }),
        ),
        (
            "/api/v1/trading/purchases",
            json!({
                "supplier_id": sup_id,
                "warehouse_id": wh_id,
                "item_id": item_id,
                "posting_date": "2026-01-20",
                "qty": "1",
                "unit_cost": "10000",
                "freight_cost": "0",
                "vat_rate": "0",
                "description": "Closed purchase",
                "idempotency_key": "w1012-closed-p"
            }),
        ),
        (
            "/api/v1/trading/sales",
            json!({
                "customer_id": cust_id,
                "warehouse_id": wh_id,
                "item_id": item_id,
                "posting_date": "2026-01-20",
                "qty": "1",
                "unit_price": "15000",
                "vat_rate": "0",
                "description": "Closed sale",
                "idempotency_key": "w1012-closed-s"
            }),
        ),
        (
            "/api/v1/treasury/ar/receipts",
            json!({
                "customer_id": cust_id,
                "posting_date": "2026-01-20",
                "amount": "1000",
                "description": "Closed AR",
                "idempotency_key": "w1012-closed-ar"
            }),
        ),
        (
            "/api/v1/treasury/ap/payments",
            json!({
                "supplier_id": sup_id,
                "posting_date": "2026-01-20",
                "amount": "1000",
                "description": "Closed AP",
                "idempotency_key": "w1012-closed-ap"
            }),
        ),
        (
            "/api/v1/trading/recalculate-cost",
            json!({ "posting_date": "2026-01-31" }),
        ),
    ] {
        assert_eq!(
            test::call_service(
                &app,
                test::TestRequest::post()
                    .uri(uri)
                    .cookie(cookie.clone())
                    .set_json(payload)
                    .to_request(),
            )
            .await
            .status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "expected 422 on closed period for {uri}"
        );
    }

    // Scenario K: Concurrent posting + closing on clean period 2026-03 (before 2026-02 mismatches)
    let (post_r3, close_r3) = tokio::join!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/vouchers")
                .cookie(cookie.clone())
                .set_json(json!({
                    "posting_date": "2026-03-10",
                    "description": "Concurrent March voucher",
                    "idempotency_key": "w1012-mar-conc",
                    "lines": [
                        { "account_code": "1111", "debit": "10000", "credit": "0" },
                        { "account_code": "411", "debit": "0", "credit": "10000" }
                    ]
                }))
                .to_request(),
        ),
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/periods/2026-03/close")
                .cookie(cookie.clone())
                .to_request(),
        ),
    );
    assert_eq!(close_r3.status(), StatusCode::OK);
    // Either post succeeded before close (CREATED) and was included in snapshot, or close won and post got 422 PERIOD_CLOSED.
    assert!(
        post_r3.status() == StatusCode::CREATED
            || post_r3.status() == StatusCode::UNPROCESSABLE_ENTITY
    );

    // Wave 10.14: Reopen 2026-01 (reverses 911 closing voucher + writes REOPEN_PERIOD audit), test VAT netting, and block reopening when is_year_closed = TRUE
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/periods/2026-01/reopen")
                .cookie(cookie.clone())
                .set_json(json!({ "reason": "   " }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let reopen_res: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/periods/2026-01/reopen")
            .cookie(cookie.clone())
            .set_json(json!({ "reason": "Audit adjustment" }))
            .to_request(),
    )
    .await;
    assert_eq!(reopen_res["is_closed"], json!(false));
    assert_eq!(reopen_res["reversed_vouchers"].as_array().unwrap().len(), 1);

    let reopen_audit_cnt: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_logs WHERE company_id = $1 AND action = 'REOPEN_PERIOD' AND entity_id = '2026-01'",
    )
    .bind(mst_a)
    .fetch_one(&pool_a)
    .await
    .unwrap();
    assert_eq!(reopen_audit_cnt, 1);

    // Post VAT 1331 (100,000) and 3331 (150,000) in reopened 2026-01, then run vat-netting -> netted 100,000
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/vouchers")
                .cookie(cookie.clone())
                .set_json(json!({
                    "posting_date": "2026-01-25",
                    "description": "Input & Output VAT",
                    "idempotency_key": "w1014-vat-1",
                    "lines": [
                        { "account_code": "1331", "debit": "100000", "credit": "0" },
                        { "account_code": "1111", "debit": "50000", "credit": "0" },
                        { "account_code": "3331", "debit": "0", "credit": "150000" }
                    ]
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );
    let vat_net: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/periods/2026-01/vat-netting")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(
        vat_net["netted_amount"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(100_000, 0)
    );

    // Wave 10.15: Dashboard KPIs return live GL balances (not 0)
    let kpis: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/dashboard-kpis?as_of=2026-03-31")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert!(
        kpis["cash_and_bank"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap()
            != Decimal::ZERO
    );

    // Fiscal year lock blocks reopening
    sqlx::query("UPDATE accounting_periods SET is_closed = TRUE, is_year_closed = TRUE WHERE company_id = $1 AND period_code = '2026-01'")
        .bind(mst_a)
        .execute(&pool_a)
        .await
        .unwrap();
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/periods/2026-01/reopen")
                .cookie(cookie.clone())
                .set_json(json!({ "reason": "Try after year close" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Scenario C, E, F in 2026-02: Controlled mismatch detection
    // 1. AR mismatch (Scenario E): post manual GL 131 without ar_ap_ledger
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/vouchers")
                .cookie(cookie.clone())
                .set_json(json!({
                    "posting_date": "2026-02-05",
                    "description": "Unmatched AR 131",
                    "idempotency_key": "w1012-ar-mis",
                    "lines": [
                        { "account_code": "131", "debit": "50000", "credit": "0" },
                        { "account_code": "5111", "debit": "0", "credit": "50000" }
                    ]
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );
    // 2. AP mismatch (Scenario F): post manual GL 331 without ar_ap_ledger
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/vouchers")
                .cookie(cookie.clone())
                .set_json(json!({
                    "posting_date": "2026-02-06",
                    "description": "Unmatched AP 331",
                    "idempotency_key": "w1012-ap-mis",
                    "lines": [
                        { "account_code": "642", "debit": "30000", "credit": "0" },
                        { "account_code": "331", "debit": "0", "credit": "30000" }
                    ]
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );
    // 3. Inventory mismatch (Scenario C): manual GL 156 without inventory_balances
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/vouchers")
                .cookie(cookie.clone())
                .set_json(json!({
                    "posting_date": "2026-02-07",
                    "description": "Unmatched GL 156",
                    "idempotency_key": "w1012-inv-mis",
                    "lines": [
                        { "account_code": "156", "debit": "20000", "credit": "0" },
                        { "account_code": "411", "debit": "0", "credit": "20000" }
                    ]
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    let hc_feb: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/periods/2026-02/health-check")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(hc_feb["overall_readiness"], json!("BLOCKED"));
    let feb_checks = hc_feb["checks"].as_array().unwrap();
    for (code, expected_amt) in [
        ("INVENTORY_RECONCILIATION", Decimal::new(-20_000, 0)),
        ("AR_RECONCILIATION", Decimal::new(-50_000, 0)),
        ("AP_RECONCILIATION", Decimal::new(-30_000, 0)),
    ] {
        let chk = feb_checks.iter().find(|c| c["code"] == code).unwrap();
        assert_eq!(chk["status"], json!("BLOCKED"), "check={code}");
        assert_eq!(
            chk["amount"].as_str().unwrap().parse::<Decimal>().unwrap(),
            expected_amt,
            "amount for {code}"
        );
    }
}
