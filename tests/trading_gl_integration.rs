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

    // Inter-warehouse transfer (15 units wh1 -> wh2): zero GL impact
    let xfer_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/transfers")
            .cookie(cookie.clone())
            .set_json(json!({
                "from_warehouse_id": wh1_id,
                "to_warehouse_id": wh2_id,
                "item_id": item_id,
                "movement_date": "2026-12-13",
                "qty": "15"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(xfer_resp.status(), StatusCode::CREATED);
    let xfer_body: Value = test::read_body_json(xfer_resp).await;
    assert_eq!(xfer_body["gl_impact"], json!(false));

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

    // Scenario 7: Close period -> trading purchase, cost recalc, and AR receipt all blocked (422)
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
