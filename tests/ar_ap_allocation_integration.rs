//! Live PostgreSQL integration tests for Wave 10.16 AR/AP Invoice-Level Clearing & Aging (UC-11).
//! Run with: `cargo test --test ar_ap_allocation_integration -- --ignored --nocapture`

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
async fn wave_10_16_ar_ap_allocation_and_aging() {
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

    // 1. Unauthenticated 401 checks.
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/v1/treasury/ar-ap/open-invoices?partner_type=CUSTOMER")
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/v1/treasury/ar-ap/aging?partner_type=CUSTOMER&as_of=2026-03-20")
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNAUTHORIZED
    );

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

    let mst = "0300000163";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC WAVE 10.16 AR/AP ALLOC CO")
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
    .bind("SYNTHETIC WAVE 10.16 AR/AP ALLOC CO")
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

    for (pcode, sdate, edate, closed) in [
        ("2025-12", "2025-12-01", "2025-12-31", false),
        ("2026-01", "2026-01-01", "2026-01-31", false),
        ("2026-02", "2026-02-01", "2026-02-28", false),
        ("2026-03", "2026-03-01", "2026-03-31", false),
        ("2026-04", "2026-04-01", "2026-04-30", true),
    ] {
        sqlx::query(
            "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
             VALUES ($1, $2, $3::date, $4::date, $5)",
        )
        .bind(mst)
        .bind(pcode)
        .bind(sdate)
        .bind(edate)
        .bind(closed)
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
            .set_json(json!({ "code": "SUP-16A", "name": "Supplier 16A" }))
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
            .set_json(json!({ "code": "WH-16A", "name": "Main WH" }))
            .to_request(),
    )
    .await;
    let wh_id = wh["id"].as_i64().unwrap();

    let item: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "SKU-16A", "name": "Item 16A", "uom": "PCS", "gl_inventory_account": "156" }))
            .to_request(),
    )
    .await;
    let item_id = item["id"].as_i64().unwrap();

    // Purchase 100 units @ 500 = 50,000 + 5,000 VAT = 55,000 AP on 2025-12-01.
    let pur_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/purchases")
            .cookie(cookie.clone())
            .set_json(json!({
                "supplier_id": sup_id,
                "warehouse_id": wh_id,
                "item_id": item_id,
                "posting_date": "2025-12-01",
                "qty": "100",
                "unit_cost": "500",
                "vat_rate": "10",
                "description": "Initial stock",
                "idempotency_key": "alloc-pur-1"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(pur_res.status(), StatusCode::CREATED);
    let pur_body: Value = test::read_body_json(pur_res).await;
    let pur_voucher_id = pur_body["voucher"]["id"].as_i64().unwrap();

    // Post 4 sales invoices for cust1 across all 4 aging buckets relative to 2026-03-20:
    // 2025-12-01 (109d -> >90), 2026-01-05 (74d -> 61-90), 2026-02-10 (38d -> 31-60), 2026-03-10 (10d -> 0-30).
    let mut sale_ids = Vec::new();
    for (idx, dt) in ["2025-12-01", "2026-01-05", "2026-02-10", "2026-03-10"]
        .iter()
        .enumerate()
    {
        let s_res = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/sales")
                .cookie(cookie.clone())
                .set_json(json!({
                    "customer_id": cust1_id,
                    "warehouse_id": wh_id,
                    "item_id": item_id,
                    "posting_date": dt,
                    "qty": "10",
                    "unit_price": "1000",
                    "vat_rate": "10",
                    "description": format!("Sale {idx}"),
                    "idempotency_key": format!("alloc-sale-{idx}")
                }))
                .to_request(),
        )
        .await;
        assert_eq!(s_res.status(), StatusCode::CREATED);
        let s_body: Value = test::read_body_json(s_res).await;
        sale_ids.push(s_body["voucher"]["id"].as_i64().unwrap());
    }
    // Each sale invoice AR = 10 * 1000 * 1.10 = 11,000.

    // 2. Partial + multi-invoice allocation: pay 15,000 -> 11,000 on sale[0] (full), 4,000 on sale[1] (partial).
    let r1 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar/receipts")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust1_id,
                "posting_date": "2026-03-12",
                "amount": "15000",
                "description": "Partial + full multi-invoice",
                "idempotency_key": "rcpt-multi-1",
                "allocations": [
                    { "invoice_voucher_id": sale_ids[0], "amount": "11000" },
                    { "invoice_voucher_id": sale_ids[1], "amount": "4000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(r1.status(), StatusCode::CREATED);

    // Idempotent replay -> 200 OK, still 2 allocation rows.
    let r1_replay = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar/receipts")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust1_id,
                "posting_date": "2026-03-12",
                "amount": "15000",
                "description": "Partial + full multi-invoice",
                "idempotency_key": "rcpt-multi-1",
                "allocations": [
                    { "invoice_voucher_id": sale_ids[0], "amount": "11000" },
                    { "invoice_voucher_id": sale_ids[1], "amount": "4000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(r1_replay.status(), StatusCode::OK);

    // Verify open-invoices for cust1: sale[0] is closed, sale[1] has 7000 open, sale[2] 11000, sale[3] 11000.
    let open_cust1: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri(&format!(
                "/api/v1/treasury/ar-ap/open-invoices?partner_type=CUSTOMER&partner_id={cust1_id}"
            ))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let open_arr = open_cust1.as_array().unwrap();
    assert_eq!(open_arr.len(), 3);
    assert_eq!(open_arr[0]["voucher_id"].as_i64().unwrap(), sale_ids[1]);
    assert_eq!(
        open_arr[0]["open_amount"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(7000, 0)
    );

    // 3. Excess over open amount (sale[1] has 7000 open, try 7001) -> 422 atomic!
    let before_v_cnt: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vouchers")
        .fetch_one(&client_pool)
        .await
        .unwrap();
    let r_excess = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar/receipts")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust1_id,
                "posting_date": "2026-03-13",
                "amount": "7001",
                "description": "Excess",
                "idempotency_key": "rcpt-excess",
                "allocations": [{ "invoice_voucher_id": sale_ids[1], "amount": "7001" }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(r_excess.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let after_v_cnt: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vouchers")
        .fetch_one(&client_pool)
        .await
        .unwrap();
    assert_eq!(before_v_cnt, after_v_cnt);

    // 4. Sum > receipt amount -> 422.
    let r_sum_over = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar/receipts")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust1_id,
                "posting_date": "2026-03-13",
                "amount": "1000",
                "description": "Sum over",
                "idempotency_key": "rcpt-sum-over",
                "allocations": [{ "invoice_voucher_id": sale_ids[1], "amount": "2000" }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(r_sum_over.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 5. Cross-partner rejection (cust2 tries to allocate to cust1's invoice) -> 422.
    let r_cross = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar/receipts")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust2_id,
                "posting_date": "2026-03-13",
                "amount": "1000",
                "description": "Cross partner",
                "idempotency_key": "rcpt-cross",
                "allocations": [{ "invoice_voucher_id": sale_ids[1], "amount": "1000" }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(r_cross.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 6. Closed period 422.
    let r_closed = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar/receipts")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust1_id,
                "posting_date": "2026-04-05",
                "amount": "1000",
                "description": "Closed period",
                "idempotency_key": "rcpt-closed",
                "allocations": [{ "invoice_voucher_id": sale_ids[1], "amount": "1000" }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(r_closed.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 7. Unapplied credit: receipt 3000 with allocation 2000 to sale[1] (leaving 5000 open on sale[1], 1000 unapplied).
    let r_unapp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar/receipts")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust1_id,
                "posting_date": "2026-03-14",
                "amount": "3000",
                "description": "Unapplied remainder",
                "idempotency_key": "rcpt-unapp-1",
                "allocations": [{ "invoice_voucher_id": sale_ids[1], "amount": "2000" }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(r_unapp.status(), StatusCode::CREATED);

    // 8. Concurrent allocation race on sale[1] (5000 remaining): two 5000 requests -> one 201, one 422.
    let req_a = test::TestRequest::post()
        .uri("/api/v1/treasury/ar/receipts")
        .cookie(cookie.clone())
        .set_json(json!({
            "customer_id": cust1_id,
            "posting_date": "2026-03-15",
            "amount": "5000",
            "description": "Race A",
            "idempotency_key": "rcpt-race-a",
            "allocations": [{ "invoice_voucher_id": sale_ids[1], "amount": "5000" }]
        }))
        .to_request();
    let req_b = test::TestRequest::post()
        .uri("/api/v1/treasury/ar/receipts")
        .cookie(cookie.clone())
        .set_json(json!({
            "customer_id": cust1_id,
            "posting_date": "2026-03-15",
            "amount": "5000",
            "description": "Race B",
            "idempotency_key": "rcpt-race-b",
            "allocations": [{ "invoice_voucher_id": sale_ids[1], "amount": "5000" }]
        }))
        .to_request();
    let (res_a, res_b) = tokio::join!(
        test::call_service(&app, req_a),
        test::call_service(&app, req_b)
    );
    let statuses = [res_a.status(), res_b.status()];
    assert!(
        statuses.contains(&StatusCode::CREATED)
            && statuses.contains(&StatusCode::UNPROCESSABLE_ENTITY),
        "expected one 201 and one 422, got {statuses:?}"
    );

    // 9. Aging buckets as of 2026-03-20:
    // sale[0] (109d): 0 open; sale[1] (74d): 0 open; sale[2] (38d): 11,000 in 31_60; sale[3] (10d): 11,000 in 0_30.
    // unapplied_credits: 1,000 -> net_balance: 21,000.
    let aging: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/treasury/ar-ap/aging?partner_type=CUSTOMER&as_of=2026-03-20")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let aging_arr = aging["partners"].as_array().unwrap();
    let row = aging_arr
        .iter()
        .find(|r| r["partner_id"].as_i64() == Some(cust1_id))
        .expect("cust1 in aging");
    assert_eq!(
        row["bucket_0_30"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(11000, 0)
    );
    assert_eq!(
        row["bucket_31_60"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(11000, 0)
    );
    assert_eq!(
        row["bucket_61_90"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::ZERO
    );
    assert_eq!(
        row["bucket_over_90"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::ZERO
    );
    assert_eq!(
        row["unapplied_credits"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(1000, 0)
    );
    assert_eq!(
        row["net_balance"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(21000, 0)
    );

    // Reconcile net_balance against ar-ap/summary.
    let summary: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/treasury/ar-ap/summary")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let sum_cust1 = summary["ar"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"].as_i64() == Some(cust1_id))
        .unwrap();
    assert_eq!(
        sum_cust1["balance"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(21000, 0)
    );

    // 10. AP payment allocation (SUPPLIER).
    let ap_pay = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ap/payments")
            .cookie(cookie.clone())
            .set_json(json!({
                "supplier_id": sup_id,
                "posting_date": "2026-03-16",
                "amount": "20000",
                "description": "Partial AP payment",
                "idempotency_key": "ap-pay-1",
                "allocations": [{ "invoice_voucher_id": pur_voucher_id, "amount": "20000" }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(ap_pay.status(), StatusCode::CREATED);

    let ap_aging: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/treasury/ar-ap/aging?partner_type=SUPPLIER&as_of=2026-03-20")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let sup_row = ap_aging["partners"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["partner_id"].as_i64() == Some(sup_id))
        .unwrap();
    // Purchase on 2025-12-01 (109d -> >90), 55,000 - 20,000 = 35,000.
    assert_eq!(
        sup_row["bucket_over_90"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(35000, 0)
    );
    assert_eq!(
        sup_row["net_balance"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(35000, 0)
    );

    // 11. UC-10: bank_account_id GL derivation (1121), 404 missing, 422 conflicting cash_account_code.
    let bank: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/bank-accounts")
            .cookie(cookie.clone())
            .set_json(json!({
                "account_number": "1122334455",
                "bank_name": "Vietcombank",
                "gl_account_code": "1121"
            }))
            .to_request(),
    )
    .await;
    let bank_id = bank["id"].as_i64().unwrap();

    let bank_rcpt = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar/receipts")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust2_id,
                "posting_date": "2026-03-17",
                "amount": "5000",
                "bank_account_id": bank_id,
                "description": "Bank receipt UC-10",
                "idempotency_key": "uc10-bank-rcpt-1"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(bank_rcpt.status(), StatusCode::CREATED);
    let bank_rcpt_body: Value = test::read_body_json(bank_rcpt).await;
    let bank_vid = bank_rcpt_body["voucher"]["id"].as_i64().unwrap();
    let dr_1121: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(debit), 0) FROM voucher_lines WHERE voucher_id = $1 AND account_code = '1121'",
    )
    .bind(bank_vid)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(dr_1121, Decimal::new(5000, 0));

    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/treasury/ar/receipts")
                .cookie(cookie.clone())
                .set_json(json!({
                    "customer_id": cust2_id,
                    "posting_date": "2026-03-17",
                    "amount": "1000",
                    "bank_account_id": 999999,
                    "description": "Missing bank",
                    "idempotency_key": "uc10-bank-missing"
                }))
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
                .uri("/api/v1/treasury/ap/payments")
                .cookie(cookie.clone())
                .set_json(json!({
                    "supplier_id": sup_id,
                    "posting_date": "2026-03-17",
                    "amount": "1000",
                    "bank_account_id": bank_id,
                    "cash_account_code": "1111",
                    "description": "Conflict bank vs cash",
                    "idempotency_key": "uc10-bank-conflict"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
}
