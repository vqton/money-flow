//! Live PostgreSQL integration tests for Wave 10.9 Trading-to-GL, AR/AP, Inventory, and D-02 Reporting.
//! Run with: `cargo test --test trading_gl_integration -- --ignored --nocapture`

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

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn wave_10_9_trading_gl_ar_ap_reconciliation_roundtrip() {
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

    let mst = "0300000099";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC WAVE 10.9 TRADING CO")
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
    .expect("drop db");
    sqlx::query(&format!(r#"CREATE DATABASE "{db_name}" ENCODING 'UTF8'"#))
        .execute(&admin_pool)
        .await
        .expect("create db");

    let client_url = format!("postgres://dev:123456@127.0.0.1:5432/{db_name}");
    let client_pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&client_url)
        .await
        .expect("connect client db");
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .expect("run 0001..0008 migrations");

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, 'SYNTHETIC WAVE 10.9 TRADING CO', 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    let login_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": "owner", "password": "admin123" }))
            .to_request(),
    )
    .await;
    let cookie = login_resp.response().cookies().next().unwrap().into_owned();
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/firm/clients/{mst}/switch"))
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

    // Seed COA & open period 2026-12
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
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/periods")
                .cookie(cookie.clone())
                .set_json(json!({ "period_code": "2026-12", "start_date": "2026-12-01", "end_date": "2026-12-31" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // Master data: Supplier, Customer, 2 Warehouses, Item
    let sup: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/suppliers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "NCC01", "name": "Nha cung cap 1" }))
            .to_request(),
    )
    .await;
    let sup_id = sup["id"].as_i64().unwrap();

    let cust: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/customers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "KH01", "name": "Khach hang 1" }))
            .to_request(),
    )
    .await;
    let cust_id = cust["id"].as_i64().unwrap();

    let wh1: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "KHO1", "name": "Kho chinh" }))
            .to_request(),
    )
    .await;
    let wh1_id = wh1["id"].as_i64().unwrap();

    let wh2: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "KHO2", "name": "Kho phu" }))
            .to_request(),
    )
    .await;
    let wh2_id = wh2["id"].as_i64().unwrap();

    let item: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "SP01", "name": "Hang hoa A", "uom": "CAI" }))
            .to_request(),
    )
    .await;
    let item_id = item["id"].as_i64().unwrap();

    // Scenario 1: Purchase 100 units @ 10,000 + freight 100,000 = 1,100,000 inv + 110,000 VAT = 1,210,000 AP
    let pur_payload = json!({
        "supplier_id": sup_id,
        "warehouse_id": wh1_id,
        "item_id": item_id,
        "posting_date": "2026-12-05",
        "qty": "100",
        "unit_cost": "10000",
        "freight_cost": "100000",
        "vat_rate": "10",
        "description": "Mua hang nhap kho + chi phi van chuyen",
        "idempotency_key": "w109-pur-001"
    });
    let pur_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/purchases")
            .cookie(cookie.clone())
            .set_json(&pur_payload)
            .to_request(),
    )
    .await;
    assert_eq!(pur_resp.status(), StatusCode::CREATED);
    let pur_body: Value = test::read_body_json(pur_resp).await;
    let pur_voucher_id = pur_body["voucher"]["id"].as_i64().unwrap();

    // Scenario 8a: Idempotent replay -> 200 OK, no duplicate; different payload -> 409 Conflict
    let pur_replay = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/purchases")
            .cookie(cookie.clone())
            .set_json(&pur_payload)
            .to_request(),
    )
    .await;
    assert_eq!(pur_replay.status(), StatusCode::OK);

    let mut bad_payload = pur_payload.clone();
    bad_payload["qty"] = json!("99");
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchases")
                .cookie(cookie.clone())
                .set_json(&bad_payload)
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CONFLICT
    );

    // Scenario 2: Partial supplier payment 500,000 -> AP balance = 1,210,000 - 500,000 = 710,000
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/treasury/ap/payments")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "posting_date": "2026-12-06",
                    "amount": "500000",
                    "cash_account_code": "1111",
                    "description": "Tra tien NCC dot 1",
                    "idempotency_key": "w109-ap-001"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // Scenario 3: Sale 40 units @ 20,000 (800,000 rev + 80,000 VAT = 880,000 AR; COGS = 40 * 11,000 = 440,000)
    let sale_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/sales")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust_id,
                "warehouse_id": wh1_id,
                "item_id": item_id,
                "posting_date": "2026-12-10",
                "qty": "40",
                "unit_price": "20000",
                "vat_rate": "10",
                "description": "Ban hang hoa A",
                "idempotency_key": "w109-sale-001"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(sale_resp.status(), StatusCode::CREATED);
    let sale_body: Value = test::read_body_json(sale_resp).await;
    assert_eq!(sale_body["cogs"], json!("440000"));

    // Idempotent replay of trading sale -> 200 OK
    let sale_replay = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/sales")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust_id,
                "warehouse_id": wh1_id,
                "item_id": item_id,
                "posting_date": "2026-12-10",
                "qty": "40",
                "unit_price": "20000",
                "vat_rate": "10",
                "description": "Ban hang hoa A",
                "idempotency_key": "w109-sale-001"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(sale_replay.status(), StatusCode::OK);

    // Scenario 4: Partial customer receipt 300,000 -> AR = 880,000 - 300,000 = 580,000
    let rcpt_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar/receipts")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust_id,
                "posting_date": "2026-12-11",
                "amount": "300000",
                "cash_account_code": "1111",
                "description": "Thu tien KH dot 1",
                "idempotency_key": "w109-ar-001"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(rcpt_resp.status(), StatusCode::CREATED);
    let rcpt_body: Value = test::read_body_json(rcpt_resp).await;
    let rcpt_voucher_id = rcpt_body["voucher"]["id"].as_i64().unwrap();

    // Scenario 5: Purchase return 10 units @ original receipt cost 11,000 (110,000) -> AP = 710,000 - 110,000 = 600,000; Inv = 50 * 11,000 = 550,000
    // Excess return beyond original receipt qty (100) with original_voucher_id -> 422
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchase-returns")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh1_id,
                    "item_id": item_id,
                    "posting_date": "2026-12-12",
                    "qty": "101",
                    "original_unit_cost": "11000",
                    "original_voucher_id": pur_voucher_id,
                    "description": "Tra lai vuot so luong goc",
                    "idempotency_key": "w109-pret-excess"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchase-returns")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh1_id,
                    "item_id": item_id,
                    "posting_date": "2026-12-12",
                    "qty": "10",
                    "original_unit_cost": "11000",
                    "original_voucher_id": pur_voucher_id,
                    "description": "Tra lai hang mua",
                    "idempotency_key": "w109-pret-001"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // Negative stock blocked on excessive sale
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/sales")
                .cookie(cookie.clone())
                .set_json(json!({
                    "customer_id": cust_id,
                    "warehouse_id": wh1_id,
                    "item_id": item_id,
                    "posting_date": "2026-12-12",
                    "qty": "999",
                    "unit_price": "20000",
                    "description": "Oversell",
                    "idempotency_key": "w109-oversell"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Inter-warehouse transfer (15 units wh1 -> wh2): zero GL impact + idempotency replay/conflict
    let xfer_payload = json!({
        "from_warehouse_id": wh1_id,
        "to_warehouse_id": wh2_id,
        "item_id": item_id,
        "movement_date": "2026-12-13",
        "qty": "15",
        "idempotency_key": "w1010-xfer-001"
    });
    let xfer_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/transfers")
            .cookie(cookie.clone())
            .set_json(&xfer_payload)
            .to_request(),
    )
    .await;
    assert_eq!(xfer_resp.status(), StatusCode::CREATED);
    let xfer_body: Value = test::read_body_json(xfer_resp).await;
    assert_eq!(xfer_body["gl_impact"], json!(false));

    let xfer_replay = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/transfers")
            .cookie(cookie.clone())
            .set_json(&xfer_payload)
            .to_request(),
    )
    .await;
    assert_eq!(xfer_replay.status(), StatusCode::OK);
    let xfer_replay_body: Value = test::read_body_json(xfer_replay).await;
    assert_eq!(xfer_replay_body["replayed"], json!(true));

    let mut bad_xfer = xfer_payload.clone();
    bad_xfer["qty"] = json!("10");
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/transfers")
                .cookie(cookie.clone())
                .set_json(&bad_xfer)
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CONFLICT
    );

    let mut bad_dest_xfer = xfer_payload.clone();
    bad_dest_xfer["to_warehouse_id"] = json!(wh2_id + 999);
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/transfers")
                .cookie(cookie.clone())
                .set_json(&bad_dest_xfer)
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CONFLICT
    );

    // Unauthenticated list endpoints must return 401
    for uri in [
        "/api/v1/trading/purchases",
        "/api/v1/trading/sales",
        "/api/v1/treasury/cash",
    ] {
        assert_eq!(
            test::call_service(&app, test::TestRequest::get().uri(uri).to_request())
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
    }

    // Wave 10.10 List endpoints return real posted purchases, sales, and cash transactions
    let pur_list: Vec<Value> = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/trading/purchases")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(pur_list.len(), 1);
    assert_eq!(pur_list[0]["qty"], json!("100.0000"));

    let sale_list: Vec<Value> = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/trading/sales")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(sale_list.len(), 1);
    assert_eq!(sale_list[0]["total"], json!("880000.0000"));

    let cash_list: Vec<Value> = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/treasury/cash")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(cash_list.len(), 2);

    // Scenario 6: Supported reversal of AR receipt -> AR returns to 880,000; unsupported inventory purchase reversal -> 422
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!(
                    "/api/v1/accounting/vouchers/{rcpt_voucher_id}/void"
                ))
                .cookie(cookie.clone())
                .set_json(json!({ "reason": "Huy phieu thu sai" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!(
                    "/api/v1/accounting/vouchers/{pur_voucher_id}/void"
                ))
                .cookie(cookie.clone())
                .set_json(json!({ "reason": "Attempt unsafe inventory void" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Scenario 8b: Concurrent trading purchases
    let (c1, c2) = tokio::join!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchases")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh1_id,
                    "item_id": item_id,
                    "posting_date": "2026-12-14",
                    "qty": "10",
                    "unit_cost": "12000",
                    "description": "Concurrent P1",
                    "idempotency_key": "w109-conc-1"
                }))
                .to_request()
        ),
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchases")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh1_id,
                    "item_id": item_id,
                    "posting_date": "2026-12-14",
                    "qty": "5",
                    "unit_cost": "14000",
                    "description": "Concurrent P2",
                    "idempotency_key": "w109-conc-2"
                }))
                .to_request()
        )
    );
    assert_eq!(c1.status(), StatusCode::CREATED);
    assert_eq!(c2.status(), StatusCode::CREATED);

    // Verify all Reconciliations: AR (880,000), AP (600,000 + 120,000 + 70,000 = 790,000), Inventory (550,000 + 190,000 = 740,000)
    let ar_ap: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/treasury/ar-ap/summary")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(ar_ap["ar_reconciled"], json!(true));
    assert_eq!(ar_ap["ar_subledger_total"], json!("880000.0000"));
    assert_eq!(ar_ap["ap_reconciled"], json!(true));
    assert_eq!(ar_ap["ap_subledger_total"], json!("790000.0000"));

    let inv_rec: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/trading/reconciliation")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(inv_rec["is_reconciled"], json!(true));
    assert_eq!(inv_rec["inventory_subledger_value"], json!("740000.0000"));
    assert_eq!(inv_rec["inventory_gl_balance"], json!("740000.0000"));

    let tb: Vec<Value> = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/gl/trial-balance?period_code=2026-12")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let total_dr: Decimal = tb
        .iter()
        .map(|r| {
            r["total_debit"]
                .as_str()
                .unwrap()
                .parse::<Decimal>()
                .unwrap()
        })
        .sum();
    let total_cr: Decimal = tb
        .iter()
        .map(|r| {
            r["total_credit"]
                .as_str()
                .unwrap()
                .parse::<Decimal>()
                .unwrap()
        })
        .sum();
    assert_eq!(total_dr, total_cr);

    let is_dto: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/income-statement?period_code=2026-12")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(is_dto["revenue"], json!("800000.0000"));
    assert_eq!(is_dto["cogs"], json!("440000.0000"));
    assert_eq!(is_dto["gross_profit"], json!("360000.0000"));
    assert_eq!(is_dto["net_profit"], json!("360000.0000"));

    // Scenario 7: Run month-end periodic costing, then close period -> trading purchase, cost recalc, and AR receipt all blocked (422)
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/recalculate-cost")
                .cookie(cookie.clone())
                .set_json(json!({ "posting_date": "2026-12-31" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );
    // Closing before P&L closing entries is blocked (Wave 10.15 CLOSING_ENTRIES).
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/periods/2026-12/close")
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/periods/2026-12/closing-entries")
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/periods/2026-12/close")
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchases")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh1_id,
                    "item_id": item_id,
                    "posting_date": "2026-12-20",
                    "qty": "1",
                    "unit_cost": "1000",
                    "description": "Closed period purchase",
                    "idempotency_key": "w109-closed-1"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/recalculate-cost")
                .cookie(cookie.clone())
                .set_json(json!({ "posting_date": "2026-12-20" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/treasury/ar/receipts")
                .cookie(cookie)
                .set_json(json!({
                    "customer_id": cust_id,
                    "posting_date": "2026-12-20",
                    "amount": "10000",
                    "description": "Closed period receipt",
                    "idempotency_key": "w109-closed-2"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn wave_10_10_1_purchase_return_cumulative_and_concurrency() {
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

    let mst = "0300000100";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC WAVE 10.10.1 RETURN CO")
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
    .expect("drop db");
    sqlx::query(&format!(r#"CREATE DATABASE "{db_name}" ENCODING 'UTF8'"#))
        .execute(&admin_pool)
        .await
        .expect("create db");

    let client_url = format!("postgres://dev:123456@127.0.0.1:5432/{db_name}");
    let client_pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&client_url)
        .await
        .expect("connect client db");
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .expect("run 0001..0010 migrations");

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, 'SYNTHETIC WAVE 10.10.1 RETURN CO', 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    let login_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": "owner", "password": "admin123" }))
            .to_request(),
    )
    .await;
    let cookie = login_resp.response().cookies().next().unwrap().into_owned();
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/firm/clients/{mst}/switch"))
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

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
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/periods")
                .cookie(cookie.clone())
                .set_json(json!({ "period_code": "2026-12", "start_date": "2026-12-01", "end_date": "2026-12-31" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    let sup: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/suppliers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "NCC01", "name": "Nha cung cap 1" }))
            .to_request(),
    )
    .await;
    let sup_id = sup["id"].as_i64().unwrap();
    let wh: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "KHO1", "name": "Kho 1" }))
            .to_request(),
    )
    .await;
    let wh_id = wh["id"].as_i64().unwrap();
    let item: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "SP01", "name": "Hang hoa", "uom": "CAI" }))
            .to_request(),
    )
    .await;
    let item_id = item["id"].as_i64().unwrap();

    // Two independent receipts for the same item: Receipt A = 100, Receipt B = 50
    let pur_a: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/purchases")
            .cookie(cookie.clone())
            .set_json(json!({
                "supplier_id": sup_id,
                "warehouse_id": wh_id,
                "item_id": item_id,
                "posting_date": "2026-12-05",
                "qty": "100",
                "unit_cost": "10000",
                "description": "Receipt A",
                "idempotency_key": "w10101-pur-a"
            }))
            .to_request(),
    )
    .await;
    let vid_a = pur_a["voucher"]["id"].as_i64().unwrap();

    let pur_b: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/purchases")
            .cookie(cookie.clone())
            .set_json(json!({
                "supplier_id": sup_id,
                "warehouse_id": wh_id,
                "item_id": item_id,
                "posting_date": "2026-12-06",
                "qty": "50",
                "unit_cost": "10000",
                "description": "Receipt B",
                "idempotency_key": "w10101-pur-b"
            }))
            .to_request(),
    )
    .await;
    let vid_b = pur_b["voucher"]["id"].as_i64().unwrap();

    // 1. Return 60 on Receipt A -> 201; idempotent replay -> 200; conflict -> 409; 41 (> 40 remaining) -> 422
    let r60_payload = json!({
        "supplier_id": sup_id,
        "warehouse_id": wh_id,
        "item_id": item_id,
        "posting_date": "2026-12-10",
        "qty": "60",
        "original_unit_cost": "10000",
        "original_voucher_id": vid_a,
        "description": "Return 60",
        "idempotency_key": "w10101-ret-60"
    });
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchase-returns")
                .cookie(cookie.clone())
                .set_json(&r60_payload)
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
                .uri("/api/v1/trading/purchase-returns")
                .cookie(cookie.clone())
                .set_json(&r60_payload)
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );
    let mut conflict_60 = r60_payload.clone();
    conflict_60["qty"] = json!("59");
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchase-returns")
                .cookie(cookie.clone())
                .set_json(&conflict_60)
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CONFLICT
    );
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchase-returns")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "posting_date": "2026-12-10",
                    "qty": "41",
                    "original_unit_cost": "10000",
                    "original_voucher_id": vid_a,
                    "description": "Excess 41",
                    "idempotency_key": "w10101-ret-41"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // 2. Concurrency test: two simultaneous 25 returns against 40 remaining -> exactly one 201 and one 422
    let (c1, c2) = tokio::join!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchase-returns")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "posting_date": "2026-12-11",
                    "qty": "25",
                    "original_unit_cost": "10000",
                    "original_voucher_id": vid_a,
                    "description": "Concurrent 25-1",
                    "idempotency_key": "w10101-conc-25a"
                }))
                .to_request()
        ),
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchase-returns")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "posting_date": "2026-12-11",
                    "qty": "25",
                    "original_unit_cost": "10000",
                    "original_voucher_id": vid_a,
                    "description": "Concurrent 25-2",
                    "idempotency_key": "w10101-conc-25b"
                }))
                .to_request()
        )
    );
    let statuses = [c1.status(), c2.status()];
    assert!(
        statuses.contains(&StatusCode::CREATED)
            && statuses.contains(&StatusCode::UNPROCESSABLE_ENTITY),
        "expected one 201 and one 422, got {statuses:?}"
    );

    // 3. Concurrent partial returns summing to exact remaining (15 = 7 + 8) -> both 201
    let (p1, p2) = tokio::join!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchase-returns")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "posting_date": "2026-12-12",
                    "qty": "7",
                    "original_unit_cost": "10000",
                    "original_voucher_id": vid_a,
                    "description": "Concurrent 7",
                    "idempotency_key": "w10101-conc-7"
                }))
                .to_request()
        ),
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchase-returns")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "posting_date": "2026-12-12",
                    "qty": "8",
                    "original_unit_cost": "10000",
                    "original_voucher_id": vid_a,
                    "description": "Concurrent 8",
                    "idempotency_key": "w10101-conc-8"
                }))
                .to_request()
        )
    );
    assert_eq!(p1.status(), StatusCode::CREATED);
    assert_eq!(p2.status(), StatusCode::CREATED);

    // Receipt A is now exhausted (0 remaining), while Receipt B still has 50 remaining
    let eligible: Vec<Value> = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/trading/purchase-returns/eligible")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let rec_a = eligible.iter().find(|r| r["voucher_id"] == vid_a).unwrap();
    let rec_b = eligible.iter().find(|r| r["voucher_id"] == vid_b).unwrap();
    assert_eq!(rec_a["returned_qty"], json!("100.0000"));
    assert_eq!(
        rec_a["remaining_qty"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::ZERO
    );
    assert_eq!(rec_b["remaining_qty"], json!("50.0000"));

    // Return full 50 on Receipt B -> 201, then reconciliation = 0 and balanced
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchase-returns")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "posting_date": "2026-12-13",
                    "qty": "50",
                    "original_unit_cost": "10000",
                    "original_voucher_id": vid_b,
                    "description": "Return B 50",
                    "idempotency_key": "w10101-ret-b50"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    let inv_rec: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/trading/reconciliation")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(inv_rec["is_reconciled"], json!(true));
    assert_eq!(
        inv_rec["inventory_subledger_value"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::ZERO
    );

    let ar_ap: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/treasury/ar-ap/summary")
            .cookie(cookie)
            .to_request(),
    )
    .await;
    assert_eq!(ar_ap["ap_reconciled"], json!(true));
    assert_eq!(
        ar_ap["ap_subledger_total"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::ZERO
    );
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn wave_10_11_periodic_weighted_average_costing_and_reconciliation() {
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

    let mst = "0300000111";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC WAVE 10.11 COSTING CO")
    .bind(&db_name)
    .execute(&control_pool)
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
        .expect("run client migrations");

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, $2, 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .bind("SYNTHETIC WAVE 10.11 COSTING CO")
    .execute(&client_pool)
    .await
    .expect("seed profile");

    for (code, name, nb) in accounting::accounting_core::foundation::default_coa_seed() {
        sqlx::query(
            "INSERT INTO chart_of_accounts (company_id, account_code, name_vi, normal_balance, is_active)
             VALUES ($1, $2, $3, $4, TRUE) ON CONFLICT DO NOTHING",
        )
        .bind(mst)
        .bind(code)
        .bind(name)
        .bind(nb)
        .execute(&client_pool)
        .await
        .expect("seed coa");
    }

    for (pcode, sdate, edate) in [
        ("2026-01", "2026-01-01", "2026-01-31"),
        ("2026-02", "2026-02-01", "2026-02-28"),
    ] {
        sqlx::query(
            "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
             VALUES ($1, $2, $3::date, $4::date, FALSE)",
        )
        .bind(mst)
        .bind(pcode)
        .bind(sdate)
        .bind(edate)
        .execute(&client_pool)
        .await
        .expect("seed period");
    }

    let login_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": "owner", "password": "admin123" }))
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

    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/firm/clients/{mst}/switch"))
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

    let sup: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/suppliers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "SUP-11", "name": "Supplier 10.11" }))
            .to_request(),
    )
    .await;
    let sup_id = sup["id"].as_i64().unwrap();

    let cust: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/customers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "CUST-11", "name": "Customer 10.11" }))
            .to_request(),
    )
    .await;
    let cust_id = cust["id"].as_i64().unwrap();

    let wh_a: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "WH-A", "name": "Warehouse A" }))
            .to_request(),
    )
    .await;
    let wh_a_id = wh_a["id"].as_i64().unwrap();

    let wh_b: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "WH-B", "name": "Warehouse B" }))
            .to_request(),
    )
    .await;
    let wh_b_id = wh_b["id"].as_i64().unwrap();

    let item1: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "SKU-A", "name": "Trading Item A", "uom": "PCS", "gl_inventory_account": "156" }))
            .to_request(),
    )
    .await;
    let item1_id = item1["id"].as_i64().unwrap();

    let item2: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "SKU-B", "name": "Freight & Return Item B", "uom": "PCS", "gl_inventory_account": "156" }))
            .to_request(),
    )
    .await;
    let item2_id = item2["id"].as_i64().unwrap();

    // Period 2026-01: Opening build-up: 100 @ 10,000 = 1,000,000 for SKU-A
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchases")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_a_id,
                    "item_id": item1_id,
                    "posting_date": "2026-01-10",
                    "qty": "100",
                    "unit_cost": "10000",
                    "freight_cost": "0",
                    "vat_rate": "0",
                    "description": "Jan opening purchase",
                    "idempotency_key": "w1011-jan-pur-1"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // Run periodic costing for 2026-01, then close 2026-01 and verify closed-period recalculation is rejected (Scenario H)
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
        StatusCode::OK
    );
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
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Period 2026-02 (Scenarios A, B, C, D, E, F, G, K):
    // 1. SKU-A: Sale 50 units on 2026-02-05 (provisional COGS = 50 * 10,000 = 500,000)
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/sales")
                .cookie(cookie.clone())
                .set_json(json!({
                    "customer_id": cust_id,
                    "warehouse_id": wh_a_id,
                    "item_id": item1_id,
                    "posting_date": "2026-02-05",
                    "qty": "50",
                    "unit_price": "15000",
                    "vat_rate": "0",
                    "description": "Feb sale 1",
                    "idempotency_key": "w1011-feb-sale-1"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // 2. SKU-A: Purchase 100 @ 12,000 = 1,200,000 into WH-B (multi-warehouse pool)
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchases")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_b_id,
                    "item_id": item1_id,
                    "posting_date": "2026-02-10",
                    "qty": "100",
                    "unit_cost": "12000",
                    "freight_cost": "0",
                    "vat_rate": "0",
                    "description": "Feb purchase WH-B",
                    "idempotency_key": "w1011-feb-pur-1"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // 3. SKU-B: Purchase 100 @ 10,000 + freight 100,000 = 1,100,000 (effective 11,000) into WH-A (Scenario C)
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchases")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_a_id,
                    "item_id": item2_id,
                    "posting_date": "2026-02-11",
                    "qty": "100",
                    "unit_cost": "10000",
                    "freight_cost": "100000",
                    "vat_rate": "0",
                    "description": "Feb purchase B with freight",
                    "idempotency_key": "w1011-feb-pur-b1"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );
    let b1_mov_id: i64 = sqlx::query_scalar(
        "SELECT id FROM inventory_movements WHERE company_id = $1 AND source_ref = 'w1011-feb-pur-b1'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();

    // 4. SKU-B: Warehouse Transfer 40 from WH-A -> WH-B (Scenario E: zero GL impact)
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/transfers")
                .cookie(cookie.clone())
                .set_json(json!({
                    "from_warehouse_id": wh_a_id,
                    "to_warehouse_id": wh_b_id,
                    "item_id": item2_id,
                    "movement_date": "2026-02-12",
                    "qty": "40",
                    "idempotency_key": "w1011-tr-1"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // 5. SKU-B: Purchase Return 10 @ original receipt cost 11,000 = 110,000 from WH-A (Scenario D)
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchase-returns")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_a_id,
                    "item_id": item2_id,
                    "posting_date": "2026-02-13",
                    "qty": "10",
                    "original_unit_cost": "11000",
                    "original_movement_id": b1_mov_id,
                    "description": "Return 10 SKU-B",
                    "idempotency_key": "w1011-ret-b1"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // 6. SKU-B: Purchase 90 @ 13,000 = 1,170,000 into WH-B, then Sale 60 from WH-B
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchases")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_b_id,
                    "item_id": item2_id,
                    "posting_date": "2026-02-14",
                    "qty": "90",
                    "unit_cost": "13000",
                    "freight_cost": "0",
                    "vat_rate": "0",
                    "description": "Feb purchase B2",
                    "idempotency_key": "w1011-feb-pur-b2"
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
                    "warehouse_id": wh_b_id,
                    "item_id": item2_id,
                    "posting_date": "2026-02-15",
                    "qty": "60",
                    "unit_price": "20000",
                    "vat_rate": "0",
                    "description": "Feb sale B1",
                    "idempotency_key": "w1011-feb-sale-b1"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // Run #1: Recalculate 2026-02
    let recalc1: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/recalculate-cost")
            .cookie(cookie.clone())
            .set_json(json!({ "posting_date": "2026-02-28" }))
            .to_request(),
    )
    .await;
    assert_eq!(recalc1["period_code"], json!("2026-02"));
    assert_eq!(recalc1["run_no"], json!(1));
    assert_eq!(recalc1["replayed"], json!(false));
    assert!(recalc1["voucher_id"].as_i64().is_some());

    let items1 = recalc1["items"].as_array().unwrap();
    let sku_a1 = items1.iter().find(|x| x["sku"] == "SKU-A").unwrap();
    assert_eq!(
        sku_a1["weighted_avg_cost"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(11_000, 0)
    );
    assert_eq!(
        sku_a1["revalued_issue_value"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(550_000, 0)
    );
    assert_eq!(
        sku_a1["delta_cogs"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(50_000, 0)
    );
    assert_eq!(
        sku_a1["ending_qty"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(150, 0)
    );
    assert_eq!(
        sku_a1["ending_value"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(1_650_000, 0)
    );

    // Scenario G: Idempotency replay with unchanged inputs
    let recalc_replay: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/recalculate-cost")
            .cookie(cookie.clone())
            .set_json(json!({ "posting_date": "2026-02-28" }))
            .to_request(),
    )
    .await;
    assert_eq!(recalc_replay["replayed"], json!(true));
    assert_eq!(recalc_replay["run_no"], json!(1));

    // Scenario G2: Add a new purchase in open 2026-02 and verify delta-only adjustment
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchases")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_a_id,
                    "item_id": item1_id,
                    "posting_date": "2026-02-20",
                    "qty": "100",
                    "unit_cost": "14000",
                    "freight_cost": "0",
                    "vat_rate": "0",
                    "description": "Feb late purchase SKU-A",
                    "idempotency_key": "w1011-feb-pur-2"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // Scenario J: Concurrent recalculation + sale on SKU-A (must serialize cleanly without deadlock)
    let (res_recalc2, res_sale2) = tokio::join!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/recalculate-cost")
                .cookie(cookie.clone())
                .set_json(json!({ "posting_date": "2026-02-28" }))
                .to_request(),
        ),
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/sales")
                .cookie(cookie.clone())
                .set_json(json!({
                    "customer_id": cust_id,
                    "warehouse_id": wh_a_id,
                    "item_id": item1_id,
                    "posting_date": "2026-02-25",
                    "qty": "10",
                    "unit_price": "18000",
                    "vat_rate": "0",
                    "description": "Feb concurrent sale",
                    "idempotency_key": "w1011-feb-sale-conc"
                }))
                .to_request(),
        ),
    );
    assert_eq!(res_recalc2.status(), StatusCode::OK);
    assert_eq!(res_sale2.status(), StatusCode::CREATED);

    // Final catch-up recalculation after concurrent sale so ending period is fully settled
    let recalc_final: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/recalculate-cost")
            .cookie(cookie.clone())
            .set_json(json!({ "posting_date": "2026-02-28" }))
            .to_request(),
    )
    .await;
    assert_eq!(recalc_final["period_code"], json!("2026-02"));

    // Phase 9 Reconciliation checks:
    // 1. Inventory subledger == GL 156
    let inv_rec: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/trading/reconciliation")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(inv_rec["is_reconciled"], json!(true), "inv_rec={inv_rec}");

    // 2. Trial Balance: total_debit == total_credit
    let tb: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/gl/trial-balance?period_code=2026-02")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let tb_rows = tb.as_array().expect("trial balance array");
    let total_debit: Decimal = tb_rows
        .iter()
        .map(|r| {
            r["total_debit"]
                .as_str()
                .unwrap()
                .parse::<Decimal>()
                .unwrap()
        })
        .sum();
    let total_credit: Decimal = tb_rows
        .iter()
        .map(|r| {
            r["total_credit"]
                .as_str()
                .unwrap()
                .parse::<Decimal>()
                .unwrap()
        })
        .sum();
    assert_eq!(total_debit, total_credit);
    assert!(total_debit > Decimal::ZERO);

    // 3. Income Statement reflects revalued COGS (632)
    let is_rep: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/income-statement?period_code=2026-02")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let cogs_val = is_rep["cogs"].as_str().unwrap().parse::<Decimal>().unwrap();
    assert!(cogs_val > Decimal::ZERO, "income statement cogs={cogs_val}");

    // 4. Audit trail recorded RECALCULATE_COST
    let audit_cnt: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_logs WHERE company_id = $1 AND action = 'RECALCULATE_COST'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert!(audit_cnt >= 2);
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn wave_10_11_1_return_variance_and_earlier_period_guard() {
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

    let mst = "0300000112";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC WAVE 10.11.1 CO")
    .bind(&db_name)
    .execute(&control_pool)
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
    .expect("drop old db");
    sqlx::query(&format!(r#"CREATE DATABASE "{db_name}" ENCODING 'UTF8'"#))
        .execute(&admin_pool)
        .await
        .expect("create db");

    let client_url = format!("postgres://dev:123456@127.0.0.1:5432/{db_name}");
    let client_pool = PgPoolOptions::new()
        .max_connections(4)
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
    .bind("SYNTHETIC WAVE 10.11.1 CO")
    .execute(&client_pool)
    .await
    .unwrap();

    for (code, name, nb) in accounting::accounting_core::foundation::default_coa_seed() {
        sqlx::query(
            "INSERT INTO chart_of_accounts (company_id, account_code, name_vi, normal_balance, is_active)
             VALUES ($1, $2, $3, $4, TRUE) ON CONFLICT DO NOTHING",
        )
        .bind(mst)
        .bind(code)
        .bind(name)
        .bind(nb)
        .execute(&client_pool)
        .await
        .unwrap();
    }

    for (pcode, sdate, edate) in [
        ("2026-01", "2026-01-01", "2026-01-31"),
        ("2026-02", "2026-02-01", "2026-02-28"),
    ] {
        sqlx::query(
            "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
             VALUES ($1, $2, $3::date, $4::date, FALSE)",
        )
        .bind(mst)
        .bind(pcode)
        .bind(sdate)
        .bind(edate)
        .execute(&client_pool)
        .await
        .unwrap();
    }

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
                .uri(&format!("/api/v1/firm/clients/{mst}/switch"))
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

    let sup: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/suppliers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "SUP-V", "name": "Supplier V" }))
            .to_request(),
    )
    .await;
    let sup_id = sup["id"].as_i64().unwrap();

    let cust: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/customers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "CUST-V", "name": "Customer V" }))
            .to_request(),
    )
    .await;
    let cust_id = cust["id"].as_i64().unwrap();

    let wh: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "WH-V", "name": "Warehouse V" }))
            .to_request(),
    )
    .await;
    let wh_id = wh["id"].as_i64().unwrap();

    let item: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "SKU-VAR", "name": "Return Variance Item", "uom": "PCS", "gl_inventory_account": "156" }))
            .to_request(),
    )
    .await;
    let item_id = item["id"].as_i64().unwrap();

    // Finding A: Purchase 1 (10 @ 10,000), Purchase 2 (10 @ 14,000), Sale (10 @ avg 12,000), Return 10 from Purchase 2 (@ 14,000)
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
                    "posting_date": "2026-01-05",
                    "qty": "10",
                    "unit_cost": "10000",
                    "freight_cost": "0",
                    "vat_rate": "0",
                    "description": "P1",
                    "idempotency_key": "w10111-p1"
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
                .uri("/api/v1/trading/purchases")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "posting_date": "2026-01-06",
                    "qty": "10",
                    "unit_cost": "14000",
                    "freight_cost": "0",
                    "vat_rate": "0",
                    "description": "P2",
                    "idempotency_key": "w10111-p2"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );
    let p2_mov_id: i64 = sqlx::query_scalar(
        "SELECT id FROM inventory_movements WHERE company_id = $1 AND source_ref = 'w10111-p2'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();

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
                    "posting_date": "2026-01-10",
                    "qty": "10",
                    "unit_price": "20000",
                    "vat_rate": "0",
                    "description": "S1",
                    "idempotency_key": "w10111-s1"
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
                .uri("/api/v1/trading/purchase-returns")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "posting_date": "2026-01-15",
                    "qty": "10",
                    "original_unit_cost": "14000",
                    "original_movement_id": p2_mov_id,
                    "description": "R1",
                    "idempotency_key": "w10111-r1"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    let recalc_jan: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/recalculate-cost")
            .cookie(cookie.clone())
            .set_json(json!({ "posting_date": "2026-01-31" }))
            .to_request(),
    )
    .await;
    assert_eq!(recalc_jan["period_code"], json!("2026-01"));
    assert_eq!(
        recalc_jan["total_cogs_delta"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::ZERO
    );

    let inv_rec: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/trading/reconciliation")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(inv_rec["is_reconciled"], json!(true));
    assert_eq!(
        inv_rec["inventory_gl_balance"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::ZERO
    );

    let gl_632: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0) FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status = 'POSTED' AND l.account_code = '632'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(gl_632, Decimal::new(100_000, 0));

    let ap_331: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.credit - l.debit), 0) FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status = 'POSTED' AND l.account_code = '331'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(ap_331, Decimal::new(100_000, 0));

    // Finding B: Leave 2026-01 open, post a Purchase in 2026-02, then attempt recalculating 2026-01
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
                    "posting_date": "2026-02-05",
                    "qty": "5",
                    "unit_cost": "15000",
                    "freight_cost": "0",
                    "vat_rate": "0",
                    "description": "Feb P1",
                    "idempotency_key": "w10111-feb-p1"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    let before_val: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(total_value), 0) FROM inventory_balances WHERE company_id = $1",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    let before_vouchers: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM vouchers WHERE company_id = $1")
            .bind(mst)
            .fetch_one(&client_pool)
            .await
            .unwrap();
    let before_recalcs: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM inventory_cost_recalculations WHERE company_id = $1",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    let before_audits: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM audit_logs WHERE company_id = $1")
            .bind(mst)
            .fetch_one(&client_pool)
            .await
            .unwrap();

    let reject_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/recalculate-cost")
            .cookie(cookie.clone())
            .set_json(json!({ "posting_date": "2026-01-31" }))
            .to_request(),
    )
    .await;
    assert_eq!(reject_res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let reject_body: Value = test::read_body_json(reject_res).await;
    assert!(
        reject_body["message"]
            .as_str()
            .unwrap_or("")
            .contains("LATER_PERIOD_ACTIVITY_EXISTS"),
        "reject_body={reject_body}"
    );

    // Verify zero state mutation on rejection
    let after_val: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(total_value), 0) FROM inventory_balances WHERE company_id = $1",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    let after_vouchers: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM vouchers WHERE company_id = $1")
            .bind(mst)
            .fetch_one(&client_pool)
            .await
            .unwrap();
    let after_recalcs: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM inventory_cost_recalculations WHERE company_id = $1",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    let after_audits: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM audit_logs WHERE company_id = $1")
            .bind(mst)
            .fetch_one(&client_pool)
            .await
            .unwrap();
    assert_eq!(after_val, before_val);
    assert_eq!(after_vouchers, before_vouchers);
    assert_eq!(after_recalcs, before_recalcs);
    assert_eq!(after_audits, before_audits);

    // Latest open period 2026-02 still recalculates cleanly and reconciles
    let recalc_feb = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/recalculate-cost")
            .cookie(cookie.clone())
            .set_json(json!({ "posting_date": "2026-02-28" }))
            .to_request(),
    )
    .await;
    assert_eq!(recalc_feb.status(), StatusCode::OK);
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn wave_10_16_multiline_purchase_invoice() {
    let cfg = AppConfig::from_env();
    let control_pool = connect_control_pool(&cfg).await.unwrap();
    run_control_migrations(&control_pool).await.unwrap();

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(control_pool.clone()))
            .app_data(web::Data::new(cfg.clone()))
            .configure(configure_routes),
    )
    .await;

    let pw_hash = hash_password("admin123").unwrap();
    sqlx::query(
        "INSERT INTO provider_users (username, password_hash, full_name)
         VALUES ('owner', $1, 'Firm Owner') ON CONFLICT (username) DO NOTHING",
    )
    .bind(&pw_hash)
    .execute(&control_pool)
    .await
    .unwrap();

    let mst = "0300000162";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, 'SYNTHETIC WAVE 10.16 PI CO', 'ACTIVE', $2)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind(&db_name)
    .execute(&control_pool)
    .await
    .unwrap();

    let admin_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect("postgres://dev:123456@127.0.0.1:5432/postgres")
        .await
        .unwrap();
    sqlx::query(&format!(
        r#"DROP DATABASE IF EXISTS "{db_name}" WITH (FORCE)"#
    ))
    .execute(&admin_pool)
    .await
    .unwrap();
    sqlx::query(&format!(r#"CREATE DATABASE "{db_name}" ENCODING 'UTF8'"#))
        .execute(&admin_pool)
        .await
        .unwrap();

    let client_url = format!("postgres://dev:123456@127.0.0.1:5432/{db_name}");
    let client_pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&client_url)
        .await
        .unwrap();
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .unwrap();

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, 'SYNTHETIC WAVE 10.16 PI CO', 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    for (code, name, nb) in accounting::accounting_core::foundation::default_coa_seed() {
        sqlx::query(
            "INSERT INTO chart_of_accounts (company_id, account_code, name_vi, normal_balance, is_active)
             VALUES ($1, $2, $3, $4, TRUE) ON CONFLICT DO NOTHING",
        )
        .bind(mst)
        .bind(code)
        .bind(name)
        .bind(nb)
        .execute(&client_pool)
        .await
        .unwrap();
    }

    sqlx::query(
        "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
         VALUES ($1, '2026-01', '2026-01-01', '2026-01-31', FALSE),
                ($1, '2026-02', '2026-02-01', '2026-02-28', TRUE)",
    )
    .bind(mst)
    .execute(&client_pool)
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
                .uri(&format!("/api/v1/firm/clients/{mst}/switch"))
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

    let sup: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/suppliers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "SUP-PI", "name": "Supplier PI" }))
            .to_request(),
    )
    .await;
    let sup_id = sup["id"].as_i64().unwrap();

    let wh: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "WH-PI", "name": "Warehouse PI" }))
            .to_request(),
    )
    .await;
    let wh_id = wh["id"].as_i64().unwrap();

    let item1: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "PI-1", "name": "Item 1", "uom": "PCS", "gl_inventory_account": "156" }))
            .to_request(),
    )
    .await;
    let item1_id = item1["id"].as_i64().unwrap();

    let item2: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "PI-2", "name": "Item 2", "uom": "PCS", "gl_inventory_account": "156" }))
            .to_request(),
    )
    .await;
    let item2_id = item2["id"].as_i64().unwrap();

    // 2 lines (1,000,000 + 2,000,000) + freight 300,000 + VAT 10% -> 3,300,000 inv + 330,000 VAT = 3,630,000 AP
    let res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/purchase-invoices")
            .cookie(cookie.clone())
            .set_json(json!({
                "supplier_id": sup_id,
                "warehouse_id": wh_id,
                "posting_date": "2026-01-10",
                "lines": [
                    { "item_id": item1_id, "qty": "10", "unit_cost": "100000" },
                    { "item_id": item2_id, "qty": "20", "unit_cost": "100000" }
                ],
                "freight_cost": "300000",
                "vat_rate": "10",
                "description": "Multi-line PI",
                "idempotency_key": "w1016-pi-1"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::CREATED);

    // Replay (200) and conflict (409)
    let replay = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/purchase-invoices")
            .cookie(cookie.clone())
            .set_json(json!({
                "supplier_id": sup_id,
                "warehouse_id": wh_id,
                "posting_date": "2026-01-10",
                "lines": [
                    { "item_id": item1_id, "qty": "10", "unit_cost": "100000" },
                    { "item_id": item2_id, "qty": "20", "unit_cost": "100000" }
                ],
                "freight_cost": "300000",
                "vat_rate": "10",
                "description": "Multi-line PI",
                "idempotency_key": "w1016-pi-1"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(replay.status(), StatusCode::OK);

    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchase-invoices")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_id,
                    "posting_date": "2026-01-10",
                    "lines": [
                        { "item_id": item1_id, "qty": "10", "unit_cost": "100000" }
                    ],
                    "freight_cost": "0",
                    "vat_rate": "10",
                    "description": "Multi-line PI",
                    "idempotency_key": "w1016-pi-1"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CONFLICT
    );

    // Closed period -> 422
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchase-invoices")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_id,
                    "posting_date": "2026-02-05",
                    "lines": [
                        { "item_id": item1_id, "qty": "1", "unit_cost": "10000" }
                    ],
                    "freight_cost": "0",
                    "vat_rate": "0",
                    "description": "Closed period PI",
                    "idempotency_key": "w1016-pi-closed"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Verify per-item landed inventory_balances (1,100,000 and 2,200,000) and reconciliation
    let val1: Decimal = sqlx::query_scalar(
        "SELECT total_value FROM inventory_balances WHERE company_id = $1 AND item_id = $2",
    )
    .bind(mst)
    .bind(item1_id)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    let val2: Decimal = sqlx::query_scalar(
        "SELECT total_value FROM inventory_balances WHERE company_id = $1 AND item_id = $2",
    )
    .bind(mst)
    .bind(item2_id)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(val1, Decimal::new(1_100_000, 0));
    assert_eq!(val2, Decimal::new(2_200_000, 0));

    let inv_rec: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/trading/reconciliation")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(inv_rec["is_reconciled"], json!(true));
    assert_eq!(
        inv_rec["inventory_gl_balance"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(3_300_000, 0)
    );

    // Wave 10.16b: GET /api/v1/trading/movements (401 unauthenticated, 200 with RECEIPT rows)
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/v1/trading/movements")
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNAUTHORIZED
    );
    let mvt_list: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/trading/movements")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let mvt_arr = mvt_list.as_array().unwrap();
    assert_eq!(mvt_arr.len(), 2);
    assert_eq!(mvt_arr[0]["movement_type"], json!("RECEIPT"));
    assert_eq!(mvt_arr[0]["status"], json!("POSTED"));
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn service_purchase_credit_cash_idempotency_and_void_roundtrip() {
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

    let mst = "0300000127";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC SERVICE PURCHASE CO")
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
    .expect("drop db");
    sqlx::query(&format!(r#"CREATE DATABASE "{db_name}" ENCODING 'UTF8'"#))
        .execute(&admin_pool)
        .await
        .expect("create db");

    let client_url = format!("postgres://dev:123456@127.0.0.1:5432/{db_name}");
    let client_pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&client_url)
        .await
        .expect("connect client db");
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .expect("run migrations");

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, 'SYNTHETIC SERVICE PURCHASE CO', 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    // 1. Unauthenticated -> 401
    let unauth_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/service-purchases")
            .set_json(json!({}))
            .to_request(),
    )
    .await;
    assert_eq!(unauth_resp.status(), StatusCode::UNAUTHORIZED);

    let login_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": "owner", "password": "admin123" }))
            .to_request(),
    )
    .await;
    assert_eq!(login_resp.status(), StatusCode::OK);
    let cookie = login_resp.response().cookies().next().unwrap().into_owned();

    let switch_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/firm/clients/{mst}/switch"))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(switch_resp.status(), StatusCode::OK);

    let seed_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/accounts/seed")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(seed_resp.status(), StatusCode::OK);

    sqlx::query(
        "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
         VALUES ($1, '2026-12', '2026-12-01', '2026-12-31', FALSE)
         ON CONFLICT (company_id, period_code) DO UPDATE SET is_closed = FALSE",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    let sup: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/suppliers")
            .cookie(cookie.clone())
            .set_json(json!({
                "code": "NCC-SVC-01",
                "name": "Cty DV Internet VN",
                "tax_code": "0101234567"
            }))
            .to_request(),
    )
    .await;
    let supplier_id = sup["id"].as_i64().unwrap();

    // 2. Credit Service Purchase -> 201 Created + ar_ap_ledger INCREASE
    let credit_payload = json!({
        "supplier_id": supplier_id,
        "posting_date": "2026-12-15",
        "payment_mode": "CREDIT",
        "due_date": "2026-12-31",
        "description": "Thuê VP & Internet T12",
        "idempotency_key": "svc-credit-1",
        "invoice_serial": "1C26TAA",
        "invoice_no": "0000101",
        "invoice_date": "2026-12-15",
        "partner_tax_code": "0101234567",
        "lines": [
            {
                "description": "Thuê VP",
                "debit_account_code": "642",
                "amount": "10000000",
                "vat_rate": "10"
            },
            {
                "description": "Internet trả trước",
                "debit_account_code": "242",
                "amount": "2000000",
                "vat_rate": "0"
            }
        ]
    });
    let res1 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/service-purchases")
            .cookie(cookie.clone())
            .set_json(&credit_payload)
            .to_request(),
    )
    .await;
    assert_eq!(res1.status(), StatusCode::CREATED);
    let body1: Value = test::read_body_json(res1).await;
    let credit_voucher_id = body1["voucher"]["id"].as_i64().unwrap();
    assert_eq!(body1["replayed"], json!(false));
    assert_eq!(body1["subtotal"], json!("12000000"));
    assert_eq!(body1["vat_total"], json!("1000000"));
    assert_eq!(body1["grand_total"], json!("13000000"));
    assert_eq!(body1["ap_open_amount"], json!("13000000"));

    // Verify open-invoices shows the unpaid service bill
    let open_ap: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri(&format!(
                "/api/v1/treasury/ar-ap/open-invoices?partner_type=SUPPLIER&partner_id={supplier_id}"
            ))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(open_ap.as_array().unwrap().len(), 1);
    assert_eq!(open_ap[0]["voucher_id"], json!(credit_voucher_id));

    // 3. Immediate CASH Service Purchase -> 201 Created + 0 ar_ap_ledger rows
    let cash_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/service-purchases")
            .cookie(cookie.clone())
            .set_json(json!({
                "supplier_id": supplier_id,
                "posting_date": "2026-12-16",
                "payment_mode": "CASH",
                "description": "Chuyển phát nhanh",
                "idempotency_key": "svc-cash-1",
                "lines": [{
                    "description": "Phí giao nhận",
                    "debit_account_code": "642",
                    "amount": "500000",
                    "vat_rate": "10"
                }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(cash_res.status(), StatusCode::CREATED);
    let cash_body: Value = test::read_body_json(cash_res).await;
    assert_eq!(cash_body["ap_open_amount"], json!("0"));
    let cash_voucher_id = cash_body["voucher"]["id"].as_i64().unwrap();
    let cash_ap_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM ar_ap_ledger WHERE company_id = $1 AND voucher_id = $2",
    )
    .bind(mst)
    .bind(cash_voucher_id)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(cash_ap_count, 0);

    // 4. Voiding unallocated credit service purchase reverses GL and ar_ap_ledger
    let void_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!(
                "/api/v1/accounting/vouchers/{credit_voucher_id}/void"
            ))
            .cookie(cookie.clone())
            .set_json(json!({ "reason": "Hủy hóa đơn dịch vụ nhập sai" }))
            .to_request(),
    )
    .await;
    assert_eq!(void_res.status(), StatusCode::OK);

    // 5. Idempotency replay even after period close -> 200 OK, and new post -> 422 PERIOD_CLOSED
    sqlx::query(
        "UPDATE accounting_periods SET is_closed = TRUE WHERE company_id = $1 AND period_code = '2026-12'",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    let replay_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/service-purchases")
            .cookie(cookie.clone())
            .set_json(&credit_payload)
            .to_request(),
    )
    .await;
    assert_eq!(replay_res.status(), StatusCode::OK);
    let replay_body: Value = test::read_body_json(replay_res).await;
    assert_eq!(replay_body["replayed"], json!(true));

    let closed_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/service-purchases")
            .cookie(cookie.clone())
            .set_json(json!({
                "supplier_id": supplier_id,
                "posting_date": "2026-12-20",
                "payment_mode": "CREDIT",
                "description": "Kỳ đã khóa",
                "idempotency_key": "svc-closed-1",
                "lines": [{
                    "description": "DV",
                    "debit_account_code": "642",
                    "amount": "100000",
                    "vat_rate": "0"
                }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(closed_res.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn service_sale_credit_cash_idempotency_and_void_roundtrip() {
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

    let mst = "0300000128";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC SERVICE SALE CO")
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
    .expect("drop db");
    sqlx::query(&format!(r#"CREATE DATABASE "{db_name}" ENCODING 'UTF8'"#))
        .execute(&admin_pool)
        .await
        .expect("create db");

    let client_url = format!("postgres://dev:123456@127.0.0.1:5432/{db_name}");
    let client_pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&client_url)
        .await
        .expect("connect client db");
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .expect("run migrations");

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, 'SYNTHETIC SERVICE SALE CO', 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    // 1. Unauthenticated -> 401
    let unauth_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/service-sales")
            .set_json(json!({}))
            .to_request(),
    )
    .await;
    assert_eq!(unauth_resp.status(), StatusCode::UNAUTHORIZED);

    let login_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": "owner", "password": "admin123" }))
            .to_request(),
    )
    .await;
    assert_eq!(login_resp.status(), StatusCode::OK);
    let cookie = login_resp.response().cookies().next().unwrap().into_owned();

    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/firm/clients/{mst}/switch"))
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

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
         VALUES ($1, '2026-12', '2026-12-01', '2026-12-31', FALSE)
         ON CONFLICT (company_id, period_code) DO UPDATE SET is_closed = FALSE",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    let cust: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/customers")
            .cookie(cookie.clone())
            .set_json(json!({
                "code": "KH-SVC-01",
                "name": "Cty KH Tu Van VN",
                "tax_code": "0109997777"
            }))
            .to_request(),
    )
    .await;
    let customer_id = cust["id"].as_i64().unwrap();

    // 2. Credit Service Sale -> 201 Created + ar_ap_ledger CUSTOMER INCREASE
    let credit_payload = json!({
        "customer_id": customer_id,
        "posting_date": "2026-12-15",
        "payment_mode": "CREDIT",
        "due_date": "2026-12-31",
        "description": "Cung cấp dịch vụ tư vấn T12",
        "idempotency_key": "ss-credit-1",
        "invoice_serial": "1C26TAA",
        "invoice_no": "0000201",
        "invoice_date": "2026-12-15",
        "partner_tax_code": "0109997777",
        "lines": [
            {
                "description": "Tư vấn ERP",
                "credit_account_code": "5113",
                "amount": "20000000",
                "vat_rate": "10"
            },
            {
                "description": "Bảo trì phần mềm",
                "credit_account_code": "5113",
                "amount": "5000000",
                "vat_rate": "0"
            }
        ]
    });
    let res1 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/service-sales")
            .cookie(cookie.clone())
            .set_json(&credit_payload)
            .to_request(),
    )
    .await;
    assert_eq!(res1.status(), StatusCode::CREATED);
    let body1: Value = test::read_body_json(res1).await;
    let credit_voucher_id = body1["voucher"]["id"].as_i64().unwrap();
    assert_eq!(body1["replayed"], json!(false));
    assert_eq!(body1["subtotal"], json!("25000000"));
    assert_eq!(body1["vat_total"], json!("2000000"));
    assert_eq!(body1["grand_total"], json!("27000000"));
    assert_eq!(body1["ar_open_amount"], json!("27000000"));

    // Verify open-invoices shows the unpaid AR service invoice
    let open_ar: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri(&format!(
                "/api/v1/treasury/ar-ap/open-invoices?partner_type=CUSTOMER&partner_id={customer_id}"
            ))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(open_ar.as_array().unwrap().len(), 1);
    assert_eq!(open_ar[0]["voucher_id"], json!(credit_voucher_id));

    // 3. Immediate BANK Service Sale -> 201 Created + 0 ar_ap_ledger rows
    let bank_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/service-sales")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": customer_id,
                "posting_date": "2026-12-16",
                "payment_mode": "BANK",
                "description": "Thu ngay phí cài đặt",
                "idempotency_key": "ss-bank-1",
                "lines": [{
                    "description": "Cài đặt hệ thống",
                    "credit_account_code": "5113",
                    "amount": "3000000",
                    "vat_rate": "10"
                }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(bank_res.status(), StatusCode::CREATED);
    let bank_body: Value = test::read_body_json(bank_res).await;
    assert_eq!(bank_body["ar_open_amount"], json!("0"));
    let bank_voucher_id = bank_body["voucher"]["id"].as_i64().unwrap();
    let bank_ar_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM ar_ap_ledger WHERE company_id = $1 AND voucher_id = $2",
    )
    .bind(mst)
    .bind(bank_voucher_id)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(bank_ar_count, 0);

    // 4. Voiding unallocated credit service sale reverses GL and ar_ap_ledger
    let void_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!(
                "/api/v1/accounting/vouchers/{credit_voucher_id}/void"
            ))
            .cookie(cookie.clone())
            .set_json(json!({ "reason": "Hủy hóa đơn dịch vụ xuất sai" }))
            .to_request(),
    )
    .await;
    assert_eq!(void_res.status(), StatusCode::OK);

    // 5. Idempotency replay even after period close -> 200 OK, and new post -> 422 PERIOD_CLOSED
    sqlx::query(
        "UPDATE accounting_periods SET is_closed = TRUE WHERE company_id = $1 AND period_code = '2026-12'",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    let replay_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/service-sales")
            .cookie(cookie.clone())
            .set_json(&credit_payload)
            .to_request(),
    )
    .await;
    assert_eq!(replay_res.status(), StatusCode::OK);
    let replay_body: Value = test::read_body_json(replay_res).await;
    assert_eq!(replay_body["replayed"], json!(true));

    let closed_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/service-sales")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": customer_id,
                "posting_date": "2026-12-20",
                "payment_mode": "CREDIT",
                "description": "Kỳ đã khóa",
                "idempotency_key": "ss-closed-1",
                "lines": [{
                    "description": "DV",
                    "credit_account_code": "5113",
                    "amount": "100000",
                    "vat_rate": "0"
                }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(closed_res.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn sale_invoice_multiline_credit_cash_idempotency_and_stock_guard() {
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

    let mst = "0300000129";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC SALE INVOICE CO")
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
    .expect("drop db");
    sqlx::query(&format!(r#"CREATE DATABASE "{db_name}" ENCODING 'UTF8'"#))
        .execute(&admin_pool)
        .await
        .expect("create db");

    let client_url = format!("postgres://dev:123456@127.0.0.1:5432/{db_name}");
    let client_pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&client_url)
        .await
        .expect("connect client db");
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .expect("run migrations");

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, 'SYNTHETIC SALE INVOICE CO', 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    // 1. Unauthenticated -> 401
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/sale-invoices")
                .set_json(json!({}))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNAUTHORIZED
    );

    let login_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": "owner", "password": "admin123" }))
            .to_request(),
    )
    .await;
    let cookie = login_resp.response().cookies().next().unwrap().into_owned();

    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/firm/clients/{mst}/switch"))
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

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
         VALUES ($1, '2026-12', '2026-12-01', '2026-12-31', FALSE)
         ON CONFLICT (company_id, period_code) DO UPDATE SET is_closed = FALSE",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    let sup: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/suppliers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "NCC-SI", "name": "NCC Seed" }))
            .to_request(),
    )
    .await;
    let sup_id = sup["id"].as_i64().unwrap();

    let cust: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/customers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "KH-SI", "name": "Cty KH Multi", "tax_code": "0108887777" }))
            .to_request(),
    )
    .await;
    let cust_id = cust["id"].as_i64().unwrap();

    let wh: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "K01", "name": "Kho Chinh" }))
            .to_request(),
    )
    .await;
    let wh_id = wh["id"].as_i64().unwrap();

    let item1: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "LAPTOP", "name": "Laptop", "uom": "Cai" }))
            .to_request(),
    )
    .await;
    let item1_id = item1["id"].as_i64().unwrap();

    let item2: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "MOUSE", "name": "Mouse", "uom": "Cai" }))
            .to_request(),
    )
    .await;
    let item2_id = item2["id"].as_i64().unwrap();

    // Seed stock via purchase-invoices: 2 x item1 @ 10_000_000, 5 x item2 @ 200_000
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/purchase-invoices")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "warehouse_id": wh_id,
                    "posting_date": "2026-12-05",
                    "description": "Nhap kho dau thang",
                    "idempotency_key": "si-seed-pinv-1",
                    "lines": [
                        { "item_id": item1_id, "qty": "2", "unit_cost": "10000000" },
                        { "item_id": item2_id, "qty": "5", "unit_cost": "200000" }
                    ]
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // 2. Post multi-line CREDIT sale consuming all stock of item1 (qty 2) and 3 of item2
    let sale_payload = json!({
        "customer_id": cust_id,
        "warehouse_id": wh_id,
        "posting_date": "2026-12-15",
        "payment_mode": "CREDIT",
        "description": "Ban hang da dong T12",
        "idempotency_key": "si-credit-1",
        "invoice_serial": "1C26TAA",
        "invoice_no": "0000301",
        "invoice_date": "2026-12-15",
        "partner_tax_code": "0108887777",
        "lines": [
            { "item_id": item1_id, "qty": "2", "unit_price": "15000000", "vat_rate": "10" },
            { "item_id": item2_id, "qty": "3", "unit_price": "300000", "vat_rate": "8" }
        ]
    });
    let res1 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/sale-invoices")
            .cookie(cookie.clone())
            .set_json(&sale_payload)
            .to_request(),
    )
    .await;
    assert_eq!(res1.status(), StatusCode::CREATED);
    let body1: Value = test::read_body_json(res1).await;
    assert_eq!(body1["subtotal"], json!("30900000"));
    assert_eq!(body1["vat_total"], json!("3072000"));
    assert_eq!(body1["grand_total"], json!("33972000"));
    assert_eq!(body1["total_cogs"], json!("20600000"));
    assert_eq!(body1["ar_open_amount"], json!("33972000"));

    // 3. Idempotent retry AFTER stock depletion -> 200 OK (must NOT fail INSUFFICIENT_STOCK)
    let replay_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/sale-invoices")
            .cookie(cookie.clone())
            .set_json(&sale_payload)
            .to_request(),
    )
    .await;
    assert_eq!(replay_res.status(), StatusCode::OK);
    let replay_body: Value = test::read_body_json(replay_res).await;
    assert_eq!(replay_body["replayed"], json!(true));

    // 4. CASH multi-line sale on remaining 2 x item2 -> 201 Created + 0 AR open amount
    let cash_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/sale-invoices")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust_id,
                "warehouse_id": wh_id,
                "posting_date": "2026-12-16",
                "payment_mode": "CASH",
                "description": "Ban le thu tien mat",
                "idempotency_key": "si-cash-1",
                "lines": [{ "item_id": item2_id, "qty": "2", "unit_price": "300000", "vat_rate": "10" }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(cash_res.status(), StatusCode::CREATED);
    let cash_body: Value = test::read_body_json(cash_res).await;
    assert_eq!(cash_body["ar_open_amount"], json!("0"));

    // 5. Insufficient stock -> 422
    let ins_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/sale-invoices")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust_id,
                "warehouse_id": wh_id,
                "posting_date": "2026-12-17",
                "payment_mode": "CREDIT",
                "description": "Het ton kho",
                "idempotency_key": "si-insuff-1",
                "lines": [{ "item_id": item2_id, "qty": "1", "unit_price": "300000", "vat_rate": "10" }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(ins_res.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn inventory_balances_and_multiline_voucher_roundtrip() {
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

    let mst = "0300000130";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC INVENTORY UX CO")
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
    .expect("drop db");
    sqlx::query(&format!(r#"CREATE DATABASE "{db_name}" ENCODING 'UTF8'"#))
        .execute(&admin_pool)
        .await
        .expect("create db");

    let client_url = format!("postgres://dev:123456@127.0.0.1:5432/{db_name}");
    let client_pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&client_url)
        .await
        .expect("connect client db");
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .expect("run migrations");

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, 'SYNTHETIC INVENTORY UX CO', 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    // 1. Unauthenticated -> 401
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/v1/trading/inventory-balances")
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNAUTHORIZED
    );

    let login_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": "owner", "password": "admin123" }))
            .to_request(),
    )
    .await;
    let cookie = login_resp.response().cookies().next().unwrap().into_owned();

    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/firm/clients/{mst}/switch"))
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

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
         VALUES ($1, '2026-12', '2026-12-01', '2026-12-31', FALSE)
         ON CONFLICT (company_id, period_code) DO UPDATE SET is_closed = FALSE",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    let wh1: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "K01", "name": "Kho Ha Noi" }))
            .to_request(),
    )
    .await;
    let wh1_id = wh1["id"].as_i64().unwrap();

    let wh2: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "K02", "name": "Kho HCM" }))
            .to_request(),
    )
    .await;
    let wh2_id = wh2["id"].as_i64().unwrap();

    let item1: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "VT01", "name": "Vat tu 1", "uom": "Cai" }))
            .to_request(),
    )
    .await;
    let item1_id = item1["id"].as_i64().unwrap();

    let item2: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "VT02", "name": "Vat tu 2", "uom": "Cai" }))
            .to_request(),
    )
    .await;
    let item2_id = item2["id"].as_i64().unwrap();

    // 2. Multi-line RECEIPT -> 201 Created
    let rcpt_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/inventory-vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "movement_type": "RECEIPT",
                "warehouse_id": wh1_id,
                "counterpart_account_code": "1111",
                "posting_date": "2026-12-10",
                "description": "Nhap kho da dong T12",
                "idempotency_key": "inv-rcpt-1",
                "lines": [
                    { "item_id": item1_id, "qty": "10", "unit_cost": "100000" },
                    { "item_id": item2_id, "qty": "5", "unit_cost": "200000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(rcpt_res.status(), StatusCode::CREATED);

    // 3. Multi-line TRANSFER (K01 -> K02) -> 201 Created, gl_impact = false
    let xfer_payload = json!({
        "movement_type": "TRANSFER",
        "warehouse_id": wh1_id,
        "to_warehouse_id": wh2_id,
        "posting_date": "2026-12-15",
        "description": "Dieu chuyen K01 -> K02",
        "idempotency_key": "inv-xfer-multi-1",
        "lines": [
            { "item_id": item1_id, "qty": "4" },
            { "item_id": item2_id, "qty": "2" }
        ]
    });
    let xfer_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/inventory-vouchers")
            .cookie(cookie.clone())
            .set_json(&xfer_payload)
            .to_request(),
    )
    .await;
    assert_eq!(xfer_res.status(), StatusCode::CREATED);
    let xfer_body: Value = test::read_body_json(xfer_res).await;
    assert_eq!(xfer_body["gl_impact"], json!(false));
    assert_eq!(xfer_body["total_qty"], json!("6"));
    assert_eq!(xfer_body["total_value"], json!("800000"));

    // 4. Idempotent replay of transfer -> 200 OK
    let replay_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/inventory-vouchers")
            .cookie(cookie.clone())
            .set_json(&xfer_payload)
            .to_request(),
    )
    .await;
    assert_eq!(replay_res.status(), StatusCode::OK);
    let replay_body: Value = test::read_body_json(replay_res).await;
    assert_eq!(replay_body["replayed"], json!(true));

    // 5. GET /api/v1/trading/inventory-balances -> 4 rows (2 items x 2 warehouses)
    let bals: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/trading/inventory-balances")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(bals.as_array().unwrap().len(), 4);

    // 6. 422 guards: same warehouse TRANSFER and INSUFFICIENT_STOCK
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/inventory-vouchers")
                .cookie(cookie.clone())
                .set_json(json!({
                    "movement_type": "TRANSFER",
                    "warehouse_id": wh1_id,
                    "to_warehouse_id": wh1_id,
                    "posting_date": "2026-12-16",
                    "description": "Same WH",
                    "idempotency_key": "inv-same-wh",
                    "lines": [{ "item_id": item1_id, "qty": "1" }]
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/inventory-vouchers")
                .cookie(cookie.clone())
                .set_json(json!({
                    "movement_type": "ISSUE",
                    "warehouse_id": wh1_id,
                    "counterpart_account_code": "642",
                    "posting_date": "2026-12-16",
                    "description": "Overdraw",
                    "idempotency_key": "inv-overdraw",
                    "lines": [{ "item_id": item1_id, "qty": "999" }]
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
}
