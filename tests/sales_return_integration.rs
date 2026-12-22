//! Live PostgreSQL integration tests for Wave 10.16 Sales Return (521) & Periodic Costing.
//! Run with: `cargo test --test sales_return_integration -- --ignored --nocapture`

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
async fn wave_10_16_sales_return_521_and_concurrency() {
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
    .unwrap();

    let mst = "0300000161";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC WAVE 10.16 SALES RETURN CO")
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
        .max_connections(8)
        .connect(&client_url)
        .await
        .unwrap();
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .unwrap();

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, $2, 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .bind("SYNTHETIC WAVE 10.16 SALES RETURN CO")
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
            .set_json(json!({ "code": "SUP-16", "name": "Supplier 16" }))
            .to_request(),
    )
    .await;
    let sup_id = sup["id"].as_i64().unwrap();

    let cust1: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/customers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "CUST-16A", "name": "Customer 16A" }))
            .to_request(),
    )
    .await;
    let cust1_id = cust1["id"].as_i64().unwrap();

    let cust2: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/customers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "CUST-16B", "name": "Customer 16B" }))
            .to_request(),
    )
    .await;
    let cust2_id = cust2["id"].as_i64().unwrap();

    let wh: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "WH-16", "name": "Warehouse 16" }))
            .to_request(),
    )
    .await;
    let wh_id = wh["id"].as_i64().unwrap();

    let item: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "SKU-16", "name": "Item 16", "uom": "PCS", "gl_inventory_account": "156" }))
            .to_request(),
    )
    .await;
    let item_id = item["id"].as_i64().unwrap();

    // Purchase 10 @ 10,000, Sale 10 @ 20,000 (VAT 10% -> 220,000 AR)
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
                    "idempotency_key": "w1016-p1"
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
                    "customer_id": cust1_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "posting_date": "2026-01-10",
                    "qty": "10",
                    "unit_price": "20000",
                    "vat_rate": "10",
                    "description": "S1",
                    "idempotency_key": "w1016-s1"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );
    let sale_mov_id: i64 = sqlx::query_scalar(
        "SELECT id FROM inventory_movements WHERE company_id = $1 AND source_ref = 'w1016-s1' AND movement_type = 'ISSUE'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();

    // 1. Return 4 @ 20,000 (VAT 10% -> 88,000 AR decrease, 40,000 COGS reversal)
    let ret1 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/sales-returns")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust1_id,
                "warehouse_id": wh_id,
                "item_id": item_id,
                "original_movement_id": sale_mov_id,
                "posting_date": "2026-01-15",
                "qty": "4",
                "unit_price": "20000",
                "vat_rate": "10",
                "description": "Sales return 1",
                "idempotency_key": "w1016-sr1"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(ret1.status(), StatusCode::CREATED);

    // 3. Idempotent replay (200) and conflict (409)
    let replay = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/sales-returns")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust1_id,
                "warehouse_id": wh_id,
                "item_id": item_id,
                "original_movement_id": sale_mov_id,
                "posting_date": "2026-01-15",
                "qty": "4",
                "unit_price": "20000",
                "vat_rate": "10",
                "description": "Sales return 1",
                "idempotency_key": "w1016-sr1"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(replay.status(), StatusCode::OK);
    let replay_json: Value = test::read_body_json(replay).await;
    assert_eq!(replay_json["replayed"], json!(true));

    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/sales-returns")
                .cookie(cookie.clone())
                .set_json(json!({
                    "customer_id": cust1_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "original_movement_id": sale_mov_id,
                    "posting_date": "2026-01-15",
                    "qty": "3",
                    "unit_price": "20000",
                    "vat_rate": "10",
                    "description": "Sales return 1",
                    "idempotency_key": "w1016-sr1"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CONFLICT
    );

    // 4. Customer mismatch -> 422
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/sales-returns")
                .cookie(cookie.clone())
                .set_json(json!({
                    "customer_id": cust2_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "original_movement_id": sale_mov_id,
                    "posting_date": "2026-01-15",
                    "qty": "1",
                    "unit_price": "20000",
                    "vat_rate": "10",
                    "description": "Wrong customer",
                    "idempotency_key": "w1016-sr-wrongcust"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Verify GL 521, 632, AR, Inventory balances after first return (4 units)
    let gl_521: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0) FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status = 'POSTED' AND l.account_code = '521'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(gl_521, Decimal::new(80_000, 0));

    let gl_632: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0) FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status = 'POSTED' AND l.account_code = '632'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(gl_632, Decimal::new(60_000, 0));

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
        Decimal::new(40_000, 0)
    );

    let ar_ap: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/treasury/ar-ap/summary")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(ar_ap["ar_reconciled"], json!(true));
    assert_eq!(
        ar_ap["ar_subledger_total"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(132_000, 0)
    );

    // 7. Periodic costing after return: issue_qty = 10 - 4 = 6, is_reconciled == true
    let recalc: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/recalculate-cost")
            .cookie(cookie.clone())
            .set_json(json!({ "posting_date": "2026-01-31" }))
            .to_request(),
    )
    .await;
    let item_recalc = &recalc["items"].as_array().unwrap()[0];
    assert_eq!(
        item_recalc["issue_qty"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(6, 0)
    );

    // 2 & 6. Concurrency: remaining returnable = 6; two simultaneous returns of 6 -> 1 succeeds (201), 1 fails (422)
    let (c1, c2) = tokio::join!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/sales-returns")
                .cookie(cookie.clone())
                .set_json(json!({
                    "customer_id": cust1_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "original_movement_id": sale_mov_id,
                    "posting_date": "2026-01-20",
                    "qty": "6",
                    "unit_price": "20000",
                    "vat_rate": "10",
                    "description": "Conc return A",
                    "idempotency_key": "w1016-sr-conc-a"
                }))
                .to_request(),
        ),
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/sales-returns")
                .cookie(cookie.clone())
                .set_json(json!({
                    "customer_id": cust1_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "original_movement_id": sale_mov_id,
                    "posting_date": "2026-01-20",
                    "qty": "6",
                    "unit_price": "20000",
                    "vat_rate": "10",
                    "description": "Conc return B",
                    "idempotency_key": "w1016-sr-conc-b"
                }))
                .to_request(),
        ),
    );
    let mut statuses = [c1.status(), c2.status()];
    statuses.sort_by_key(|s| s.as_u16());
    assert_eq!(
        statuses,
        [StatusCode::CREATED, StatusCode::UNPROCESSABLE_ENTITY]
    );

    // 5. Closed period -> 422 PERIOD_CLOSED
    sqlx::query("UPDATE accounting_periods SET is_closed = TRUE WHERE company_id = $1 AND period_code = '2026-02'")
        .bind(mst)
        .execute(&client_pool)
        .await
        .unwrap();
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/sales-returns")
                .cookie(cookie)
                .set_json(json!({
                    "customer_id": cust1_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "original_movement_id": sale_mov_id,
                    "posting_date": "2026-02-05",
                    "qty": "1",
                    "unit_price": "20000",
                    "vat_rate": "10",
                    "description": "Closed period return",
                    "idempotency_key": "w1016-sr-closed"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
}
