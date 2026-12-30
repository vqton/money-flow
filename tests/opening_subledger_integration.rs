//! Live PostgreSQL HTTP contract tests for `019-opening-balances-subledger-core`.
//! Run with: `cargo test --test opening_subledger_integration -- --ignored --nocapture`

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
use sqlx::{Executor, PgPool, postgres::PgPoolOptions};

async fn setup_db(mst: &str, username: &str) -> (PgPool, AppConfig) {
    let cfg = AppConfig::from_env();
    let base = cfg
        .control_database_url
        .rsplit_once('/')
        .map(|(p, _)| p)
        .expect("control url");
    let admin_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&format!("{base}/postgres"))
        .await
        .expect("connect postgres");
    let db_name = format!("accounting_client_{mst}");
    let _ = admin_pool
        .execute(format!(r#"DROP DATABASE IF EXISTS "{db_name}" WITH (FORCE)"#).as_str())
        .await;
    admin_pool.close().await;

    let control_pool = connect_control_pool(&cfg).await.expect("control pool");
    run_control_migrations(&control_pool)
        .await
        .expect("control migrations");

    let _ = sqlx::query("DELETE FROM client_user_access WHERE company_id = $1")
        .bind(mst)
        .execute(&control_pool)
        .await;
    let _ = sqlx::query("DELETE FROM client_companies WHERE company_id = $1")
        .bind(mst)
        .execute(&control_pool)
        .await;

    let hash = hash_password("TestPass@2026").expect("hash");
    sqlx::query(
        "INSERT INTO provider_users (username, password_hash, full_name, role, is_active)
         VALUES ($1, $2, 'Opening Cutover Tester', 'ADMIN', TRUE)
         ON CONFLICT (username) DO UPDATE SET password_hash = EXCLUDED.password_hash, role = 'ADMIN', is_active = TRUE",
    )
    .bind(username)
    .bind(&hash)
    .execute(&control_pool)
    .await
    .expect("seed user");

    (control_pool, cfg)
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn opening_cutover_subledger_reconciliation_idempotency_and_replacement() {
    let mst = "0108887771";
    let username = "opening_cutover_admin";
    let (control_pool, cfg) = setup_db(mst, username).await;

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(control_pool.clone()))
            .app_data(web::Data::new(cfg.clone()))
            .configure(configure_routes),
    )
    .await;

    // 1. Login & onboard client
    let login_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": username, "password": "TestPass@2026" }))
            .to_request(),
    )
    .await;
    assert_eq!(login_res.status(), StatusCode::OK);
    let cookie = login_res
        .response()
        .cookies()
        .next()
        .expect("session cookie")
        .into_owned();

    let onb_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/firm/clients")
            .cookie(cookie.clone())
            .set_json(json!({
                "company_id": mst,
                "legal_name": "Cong ty Cutover Test",
                "regime_code": "TT99_2025",
                "fiscal_year_start_month": 1,
                "functional_currency": "VND"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(onb_res.status(), StatusCode::CREATED);

    let prov_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/firm/clients/{mst}/provision"))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(prov_res.status(), StatusCode::OK);

    let act_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/firm/clients/{mst}/activate"))
            .cookie(cookie.clone())
            .set_json(json!({
                "regime_code": "TT99_2025",
                "fiscal_year_start_month": 1,
                "functional_currency": "VND"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(act_res.status(), StatusCode::OK);

    let sw_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/firm/clients/{mst}/switch"))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(sw_res.status(), StatusCode::OK);

    let seed_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/accounts/seed")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(seed_res.status(), StatusCode::OK);

    // 2. Create period + master data (customer, supplier, warehouse, item)
    let per_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/periods")
            .cookie(cookie.clone())
            .set_json(json!({
                "period_code": "2026-12",
                "start_date": "2026-12-01",
                "end_date": "2026-12-31"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(per_res.status(), StatusCode::CREATED);

    let cust: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/customers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "KH-01", "name": "Khach hang Dau ky" }))
            .to_request(),
    )
    .await;
    let cust_id = cust["id"].as_i64().expect("cust id");

    let cust2: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/customers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "KH-02", "name": "Khach hang USD" }))
            .to_request(),
    )
    .await;
    let cust2_id = cust2["id"].as_i64().expect("cust2 id");

    let sup: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/suppliers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "NCC-01", "name": "Nha cung cap Dau ky" }))
            .to_request(),
    )
    .await;
    let sup_id = sup["id"].as_i64().expect("sup id");

    let wh: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "KHO-01", "name": "Kho chinh" }))
            .to_request(),
    )
    .await;
    let wh_id = wh["id"].as_i64().expect("wh id");

    let item: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({
                "sku": "VT-01",
                "name": "Hang hoa A",
                "uom": "CAI",
                "gl_inventory_account": "156",
                "gl_cogs_account": "632",
                "gl_revenue_account": "5111"
            }))
            .to_request(),
    )
    .await;
    let item_id = item["id"].as_i64().expect("item id");

    // 3. Reject naked control account GL row (`1311`) with 422
    let naked_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/opening-balances")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-01",
                "idempotency_key": "open-naked-1",
                "rows": [
                    { "code": "1311", "debit": "1000000", "credit": "0" },
                    { "code": "4111", "debit": "0", "credit": "1000000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(naked_res.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 4. Post full GL + AR/AP + Inventory opening cutover (201)
    let cutover_payload = json!({
        "posting_date": "2026-12-01",
        "idempotency_key": "open-cutover-v1",
        "rows": [
            { "code": "1111", "debit": "50000000", "credit": "0" },
            { "code": "4111", "debit": "0", "credit": "72500000" }
        ],
        "ar_ap_items": [
            {
                "partner_type": "CUSTOMER",
                "partner_id": cust_id,
                "account_code": "131",
                "reference_no": "OB-AR-001",
                "currency_code": "VND",
                "exchange_rate": "1",
                "debit": "30000000",
                "credit": "0"
            },
            {
                "partner_type": "CUSTOMER",
                "partner_id": cust2_id,
                "account_code": "131",
                "reference_no": "OB-AR-USD",
                "currency_code": "USD",
                "exchange_rate": "25000",
                "foreign_amount": "100",
                "debit": "0",
                "credit": "0"
            },
            {
                "partner_type": "SUPPLIER",
                "partner_id": sup_id,
                "account_code": "331",
                "reference_no": "OB-AP-001",
                "currency_code": "VND",
                "exchange_rate": "1",
                "debit": "0",
                "credit": "20000000"
            }
        ],
        "inventory_items": [
            {
                "warehouse_id": wh_id,
                "item_id": item_id,
                "account_code": "156",
                "qty_on_hand": "10",
                "total_value": "10000000"
            }
        ]
    });

    let post_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/opening-balances")
            .cookie(cookie.clone())
            .set_json(&cutover_payload)
            .to_request(),
    )
    .await;
    let status = post_res.status();
    let body_bytes = test::read_body(post_res).await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "post_res body={}",
        String::from_utf8_lossy(&body_bytes)
    );

    // 5. Idempotency replay (200) & payload mismatch (409)
    let replay_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/opening-balances")
            .cookie(cookie.clone())
            .set_json(&cutover_payload)
            .to_request(),
    )
    .await;
    assert_eq!(replay_res.status(), StatusCode::OK);

    let conflict_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/opening-balances")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-01",
                "idempotency_key": "open-cutover-v1",
                "rows": [
                    { "code": "1111", "debit": "60000000", "credit": "0" },
                    { "code": "4111", "debit": "0", "credit": "60000000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(conflict_res.status(), StatusCode::CONFLICT);

    // 6. Reconcile AR/AP and Trading Inventory (difference == 0)
    let arap_rec: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/treasury/ar-ap/reconciliation")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let ar_sub: Decimal = arap_rec["ar_subledger_balance"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .expect("ar_subledger_balance");
    let ap_sub: Decimal = arap_rec["ap_subledger_balance"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .expect("ap_subledger_balance");
    assert_eq!(ar_sub, Decimal::new(32_500_000, 0));
    assert_eq!(ap_sub, Decimal::new(20_000_000, 0));

    let inv_rec: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/trading/reconciliation")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(inv_rec["is_reconciled"], true);

    // 7. GET snapshot includes rows + ar_ap_items + inventory_items
    let get_snap: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/opening-balances")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(get_snap["ar_ap_items"].as_array().map(|a| a.len()), Some(3));
    assert_eq!(
        get_snap["inventory_items"].as_array().map(|a| a.len()),
        Some(1)
    );

    // 8. Safe replacement before live transactions -> succeeds (201)
    let replace_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/opening-balances")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-01",
                "idempotency_key": "open-cutover-v2",
                "rows": [
                    { "code": "1111", "debit": "55000000", "credit": "0" },
                    { "code": "4111", "debit": "0", "credit": "77500000" }
                ],
                "ar_ap_items": cutover_payload["ar_ap_items"],
                "inventory_items": cutover_payload["inventory_items"]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(replace_res.status(), StatusCode::CREATED);

    // 9. Post Day-1 customer receipt against opening invoice -> succeeds, then replacement blocked (422)
    let open_inv: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri(&format!(
                "/api/v1/treasury/ar-ap/open-invoices?partner_type=CUSTOMER&partner_id={cust_id}"
            ))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let open_vid = open_inv[0]["voucher_id"].as_i64().expect("open voucher id");

    let rcpt_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar/receipts")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust_id,
                "posting_date": "2026-12-05",
                "amount": "10000000",
                "cash_account_code": "1111",
                "description": "Thu no dau ky",
                "idempotency_key": "rcpt-open-1",
                "allocations": [{ "invoice_voucher_id": open_vid, "amount": "10000000" }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(rcpt_res.status(), StatusCode::CREATED);

    // Verify KH-02 (USD opening customer) on the SAME opening voucher still has full 2,500,000 open!
    let open_inv2: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri(&format!(
                "/api/v1/treasury/ar-ap/open-invoices?partner_type=CUSTOMER&partner_id={cust2_id}"
            ))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(open_inv2.as_array().map(|a| a.len()), Some(1));
    let cust2_open: Decimal = open_inv2[0]["open_amount"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .expect("cust2 open_amount");
    assert_eq!(cust2_open, Decimal::new(2_500_000, 0));

    // Day-1 sale + periodic costing recalculation uses OPENING stock (10 qty @ 1,000,000)
    let sale_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/sales")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust_id,
                "warehouse_id": wh_id,
                "item_id": item_id,
                "posting_date": "2026-12-06",
                "qty": "2",
                "unit_price": "1500000",
                "vat_rate": "10",
                "description": "Ban hang tu ton dau ky",
                "idempotency_key": "sale-open-1"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(sale_res.status(), StatusCode::CREATED);

    let cost_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/recalculate-cost")
            .cookie(cookie.clone())
            .set_json(json!({ "posting_date": "2026-12-31", "idempotency_key": "cost-open-1" }))
            .to_request(),
    )
    .await;
    assert_eq!(cost_res.status(), StatusCode::OK);

    let blocked_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/opening-balances")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-01",
                "idempotency_key": "open-cutover-v3",
                "rows": [
                    { "code": "1111", "debit": "55000000", "credit": "0" },
                    { "code": "4111", "debit": "0", "credit": "55000000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(blocked_res.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
