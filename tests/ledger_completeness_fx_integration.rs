//! Live PostgreSQL HTTP contract tests for `011-ledger-completeness-fx`:
//! - US1: Atomic subledger void & reversal (inventory + project WIP + allocation guard)
//! - US2: Fixed asset disposal & liquidation
//! - US3: Multi-currency AR/AP settlement & realized FX gain/loss (515/635)
//!
//! Run with: `cargo test --test ledger_completeness_fx_integration -- --ignored`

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

async fn setup_client_db(mst: &str, username: &str) -> (PgPool, AppConfig, String) {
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

    let hash = hash_password("TestPass@2026").expect("hash");
    sqlx::query(
        "INSERT INTO provider_users (username, password_hash, full_name, role, is_active)
         VALUES ($1, $2, 'Ledger Test Admin', 'ADMIN', TRUE)
         ON CONFLICT (username) DO UPDATE SET password_hash = EXCLUDED.password_hash, role = 'ADMIN', is_active = TRUE",
    )
    .bind(username)
    .bind(&hash)
    .execute(&control_pool)
    .await
    .expect("seed user");

    let client_url = format!("{base}/{db_name}");
    (control_pool, cfg, client_url)
}

macro_rules! bootstrap_client_app {
    ($mst:expr, $username:expr) => {{
        let (control_pool, cfg, client_url) = setup_client_db($mst, $username).await;
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(control_pool.clone()))
                .app_data(web::Data::new(cfg.clone()))
                .configure(configure_routes),
        )
        .await;

        let login_res = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/auth/login")
                .set_json(json!({ "username": $username, "password": "TestPass@2026" }))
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

        let _ = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/firm/clients")
                .cookie(cookie.clone())
                .set_json(json!({
                    "company_id": $mst,
                    "legal_name": format!("Cong ty Test {}", $mst),
                    "regime_code": "TT99_2025",
                    "fiscal_year_start_month": 1
                }))
                .to_request(),
        )
        .await;
        assert_eq!(
            test::call_service(
                &app,
                test::TestRequest::post()
                    .uri(&format!("/api/v1/firm/clients/{}/provision", $mst))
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
                    .uri(&format!("/api/v1/firm/clients/{}/activate", $mst))
                    .cookie(cookie.clone())
                    .set_json(json!({
                        "regime_code": "TT99_2025",
                        "fiscal_year_start_month": 1,
                        "functional_currency": "VND"
                    }))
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
                    .uri(&format!("/api/v1/firm/clients/{}/switch", $mst))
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
                    .set_json(json!({
                        "period_code": "2026-12",
                        "start_date": "2026-12-01",
                        "end_date": "2026-12-31"
                    }))
                    .to_request(),
            )
            .await
            .status(),
            StatusCode::CREATED
        );
        let client_pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(&client_url)
            .await
            .expect("connect client pool");
        (control_pool, cfg, app, cookie, client_pool)
    }};
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn us1_subledger_void_inventory_and_wip() {
    let mst = "0107771111";
    let (_control_pool, _cfg, app, cookie, client_pool) =
        bootstrap_client_app!(mst, "us1_void_admin");

    // Seed warehouse & item
    let wh_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "KHO1", "name": "Kho chinh" }))
            .to_request(),
    )
    .await;
    assert_eq!(wh_res.status(), StatusCode::CREATED);
    let wh: Value = test::read_body_json(wh_res).await;
    let wh_id = wh["id"].as_i64().unwrap();

    let item_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "SKU01", "name": "Hang hoa A", "uom": "CAI", "gl_inventory_account": "156" }))
            .to_request(),
    )
    .await;
    assert_eq!(item_res.status(), StatusCode::CREATED);
    let item: Value = test::read_body_json(item_res).await;
    let item_id = item["id"].as_i64().unwrap();

    // 1. Goods receipt 10 units @ 100,000 = 1,000,000
    let rec_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/receipts")
            .cookie(cookie.clone())
            .set_json(json!({
                "warehouse_id": wh_id,
                "item_id": item_id,
                "movement_date": "2026-12-05",
                "qty": "10",
                "unit_cost": "100000",
                "idempotency_key": "us1-rec-1"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(rec_res.status(), StatusCode::CREATED);
    let rec_voucher_id: i64 = sqlx::query_scalar(
        "SELECT voucher_id FROM inventory_movements WHERE company_id = $1 AND movement_type = 'RECEIPT' ORDER BY id DESC LIMIT 1",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();

    // Issue 4 units so voiding the 10-unit receipt would cause negative stock (-4) -> 422
    let iss_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/issues")
            .cookie(cookie.clone())
            .set_json(json!({
                "warehouse_id": wh_id,
                "item_id": item_id,
                "movement_date": "2026-12-06",
                "qty": "4"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(iss_res.status(), StatusCode::CREATED);
    let iss_voucher_id: i64 = sqlx::query_scalar(
        "SELECT voucher_id FROM inventory_movements WHERE company_id = $1 AND movement_type = 'ISSUE' ORDER BY id DESC LIMIT 1",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();

    let neg_void = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!(
                "/api/v1/accounting/vouchers/{rec_voucher_id}/void"
            ))
            .cookie(cookie.clone())
            .set_json(json!({ "reason": "Test negative stock guard" }))
            .to_request(),
    )
    .await;
    assert_eq!(neg_void.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // Void the issue first -> stock returns to 10; then void the receipt -> stock returns to 0
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!(
                    "/api/v1/accounting/vouchers/{iss_voucher_id}/void"
                ))
                .cookie(cookie.clone())
                .set_json(json!({ "reason": "Huy phieu xuat kho" }))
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
                    "/api/v1/accounting/vouchers/{rec_voucher_id}/void"
                ))
                .cookie(cookie.clone())
                .set_json(json!({ "reason": "Huy phieu nhap kho" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

    let (qty_on_hand, total_val): (Decimal, Decimal) = sqlx::query_as(
        "SELECT qty_on_hand, total_value FROM inventory_balances WHERE company_id = $1 AND warehouse_id = $2 AND item_id = $3",
    )
    .bind(mst)
    .bind(wh_id)
    .bind(item_id)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(qty_on_hand, Decimal::ZERO);
    assert_eq!(total_val, Decimal::ZERO);

    let gl_156: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l JOIN vouchers v ON v.id = l.voucher_id
         WHERE v.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND l.account_code = '156'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(gl_156, Decimal::ZERO);

    // 2. Construction WIP cost void -> 154 and project_costs SUM both return to 0
    let prj_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/construction/projects")
            .cookie(cookie.clone())
            .set_json(
                json!({ "code": "CT01", "name": "Cong trinh 1", "contract_value": "50000000" }),
            )
            .to_request(),
    )
    .await;
    assert_eq!(prj_res.status(), StatusCode::CREATED);
    let prj: Value = test::read_body_json(prj_res).await;
    let prj_id = prj["id"].as_i64().unwrap();

    let cost_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/construction/projects/{prj_id}/costs"))
            .cookie(cookie.clone())
            .set_json(json!({
                "cost_type": "MATERIAL",
                "amount": "12000000",
                "cost_date": "2026-12-08",
                "counterpart_account_code": "1121"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(cost_res.status(), StatusCode::CREATED);
    let cost_body: Value = test::read_body_json(cost_res).await;
    let cost_id = cost_body["id"].as_i64().unwrap();
    let wip_voucher_id: i64 = sqlx::query_scalar(
        "SELECT voucher_id FROM project_costs WHERE company_id = $1 AND id = $2",
    )
    .bind(mst)
    .bind(cost_id)
    .fetch_one(&client_pool)
    .await
    .unwrap();

    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!(
                    "/api/v1/accounting/vouchers/{wip_voucher_id}/void"
                ))
                .cookie(cookie.clone())
                .set_json(json!({ "reason": "Huy chi phi do dang nham" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

    let wip_sum: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount), 0) FROM project_costs WHERE company_id = $1 AND project_id = $2",
    )
    .bind(mst)
    .bind(prj_id)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    let gl_154: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l JOIN vouchers v ON v.id = l.voucher_id
         WHERE v.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND l.account_code = '154'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(wip_sum, Decimal::ZERO);
    assert_eq!(gl_154, Decimal::ZERO);
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn us2_fixed_asset_disposal_and_depreciation_exclusion() {
    let mst = "0107772222";
    let (_control_pool, _cfg, app, cookie, client_pool) =
        bootstrap_client_app!(mst, "us2_asset_admin");

    // 1. Unauthenticated must return 401
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/v1/assets/disposals")
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNAUTHORIZED
    );

    // 2. Create fixed asset (original_cost = 12,000,000, 12 months -> 1,000,000/month)
    let asset_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/assets/fixed-assets")
            .cookie(cookie.clone())
            .set_json(json!({
                "code": "TSCD-01",
                "name": "May in cong nghiep",
                "asset_account": "211",
                "accum_account": "214",
                "expense_account": "642",
                "original_cost": "12000000",
                "useful_life_months": 12,
                "start_date": "2026-12-01"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(asset_res.status(), StatusCode::CREATED);
    let asset: Value = test::read_body_json(asset_res).await;
    let asset_id = asset["id"].as_i64().unwrap();

    // 3. Depreciate 2026-12 -> accum = 1,000,000, NBV = 11,000,000
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/assets/depreciate-period")
                .cookie(cookie.clone())
                .set_json(json!({
                    "period_code": "2026-12",
                    "idempotency_key": "us2-dep-2026-12"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // 4. Dispose asset with 5,000,000 proceeds + 10% VAT via 1121 -> 201 Created
    let dispose_payload = json!({
        "disposal_date": "2026-12-20",
        "reason": "Thanh ly may in cu",
        "proceeds_amount": "5000000",
        "vat_rate": "0.10",
        "settlement_account": "1121",
        "idempotency_key": "us2-disp-1"
    });
    let disp_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/assets/{asset_id}/dispose"))
            .cookie(cookie.clone())
            .set_json(&dispose_payload)
            .to_request(),
    )
    .await;
    assert_eq!(disp_res.status(), StatusCode::CREATED);
    let disp: Value = test::read_body_json(disp_res).await;
    assert_eq!(disp["net_book_value"], "11000000.0000");
    assert_eq!(disp["vat_amount"], "500000.0000");

    // 5. Idempotent replay -> 200 OK; mismatch -> 409 Conflict
    let replay_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/assets/{asset_id}/dispose"))
            .cookie(cookie.clone())
            .set_json(&dispose_payload)
            .to_request(),
    )
    .await;
    assert_eq!(replay_res.status(), StatusCode::OK);

    let conflict_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/assets/{asset_id}/dispose"))
            .cookie(cookie.clone())
            .set_json(json!({
                "disposal_date": "2026-12-20",
                "reason": "Changed reason",
                "proceeds_amount": "5000000",
                "vat_rate": "0.10",
                "settlement_account": "1121",
                "idempotency_key": "us2-disp-1"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(conflict_res.status(), StatusCode::CONFLICT);

    // 6. Duplicate disposal with new key -> 422 ASSET_ALREADY_DISPOSED
    let dup_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/assets/{asset_id}/dispose"))
            .cookie(cookie.clone())
            .set_json(json!({
                "disposal_date": "2026-12-21",
                "reason": "Second dispose",
                "proceeds_amount": "0",
                "vat_rate": "0",
                "idempotency_key": "us2-disp-2"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(dup_res.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 7. Create 2027-01 period & run depreciation -> total_amount must be 0
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/periods")
                .cookie(cookie.clone())
                .set_json(json!({
                    "period_code": "2027-01",
                    "start_date": "2027-01-01",
                    "end_date": "2027-01-31"
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );
    let next_dep = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/assets/depreciate-period")
            .cookie(cookie.clone())
            .set_json(json!({
                "period_code": "2027-01",
                "idempotency_key": "us2-dep-2027-01"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(next_dep.status(), StatusCode::CREATED);
    let next_dep_body: Value = test::read_body_json(next_dep).await;
    assert_eq!(next_dep_body["total_amount"], "0");

    // 8. List disposals returns 1 row and GL 811/711/3331 are recorded
    let list_res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/assets/disposals")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(list_res.status(), StatusCode::OK);
    let rows: Vec<Value> = test::read_body_json(list_res).await;
    assert_eq!(rows.len(), 1);

    let gl_811: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l JOIN vouchers v ON v.id = l.voucher_id
         WHERE v.company_id = $1 AND v.status = 'POSTED' AND l.account_code = '811'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(gl_811, Decimal::new(11_000_000, 0));
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn us3_multicurrency_ar_ap_settlement_fx() {
    let mst = "0107773333";
    let (_control_pool, _cfg, app, cookie, client_pool) =
        bootstrap_client_app!(mst, "us3_fx_admin");

    // Seed Customer & Supplier
    let cust_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/customers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "KH-USD", "name": "Foreign Buyer Ltd" }))
            .to_request(),
    )
    .await;
    assert_eq!(cust_res.status(), StatusCode::CREATED);
    let cust_id = test::read_body_json::<Value, _>(cust_res).await["id"]
        .as_i64()
        .unwrap();

    let sup_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/suppliers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "NCC-USD", "name": "Overseas Vendor Inc" }))
            .to_request(),
    )
    .await;
    assert_eq!(sup_res.status(), StatusCode::CREATED);
    let sup_id = test::read_body_json::<Value, _>(sup_res).await["id"]
        .as_i64()
        .unwrap();

    // 1. Book USD customer invoice: 1,000 USD @ 25,000 = 25,000,000 VND
    let ar_inv_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-05",
                "description": "Export invoice 1,000 USD",
                "idempotency_key": "us3-ar-inv-1",
                "lines": [
                    { "account_code": "131", "debit": "25000000", "credit": "0" },
                    { "account_code": "5111", "debit": "0", "credit": "25000000" }
                ],
                "ar_ap_subledger": {
                    "partner_type": "CUSTOMER",
                    "partner_id": cust_id,
                    "direction": "INCREASE",
                    "amount": "25000000",
                    "currency_code": "USD",
                    "foreign_amount": "1000",
                    "exchange_rate": "25000"
                }
            }))
            .to_request(),
    )
    .await;
    assert_eq!(ar_inv_res.status(), StatusCode::CREATED);
    let ar_inv_id = test::read_body_json::<Value, _>(ar_inv_res).await["id"]
        .as_i64()
        .unwrap();

    // Verify open-invoices returns multi-currency fields
    let open_res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!(
                "/api/v1/treasury/ar-ap/open-invoices?partner_type=CUSTOMER&partner_id={cust_id}"
            ))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(open_res.status(), StatusCode::OK);
    let open_rows: Vec<Value> = test::read_body_json(open_res).await;
    assert_eq!(open_rows.len(), 1);
    assert_eq!(open_rows[0]["currency_code"], "USD");
    assert_eq!(open_rows[0]["open_foreign_amount"], "1000.0000");

    // Currency mismatch (VND receipt allocating to USD invoice) -> 422
    let mismatch_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar/receipts")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust_id,
                "posting_date": "2026-12-10",
                "amount": "25000000",
                "cash_account_code": "1121",
                "description": "Wrong currency",
                "idempotency_key": "us3-ar-mismatch",
                "allocations": [{ "invoice_voucher_id": ar_inv_id, "amount": "25000000" }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(mismatch_res.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 2. Settle USD customer invoice @ 25,500 = 25,500,000 VND -> 500,000 gain on 515
    let ar_rec_payload = json!({
        "customer_id": cust_id,
        "posting_date": "2026-12-10",
        "amount": "25500000",
        "currency_code": "USD",
        "foreign_amount": "1000",
        "exchange_rate": "25500",
        "cash_account_code": "1122",
        "description": "Thu tien USD ty gia 25500",
        "idempotency_key": "us3-ar-rec-1",
        "allocations": [{ "invoice_voucher_id": ar_inv_id, "amount": "1000", "foreign_amount": "1000" }]
    });
    let ar_rec_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar/receipts")
            .cookie(cookie.clone())
            .set_json(&ar_rec_payload)
            .to_request(),
    )
    .await;
    assert_eq!(ar_rec_res.status(), StatusCode::CREATED);
    let ar_rec_body: Value = test::read_body_json(ar_rec_res).await;
    assert_eq!(ar_rec_body["fx_gain_515"], "500000.0000");

    // Idempotent replay -> 200 OK
    let ar_replay = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar/receipts")
            .cookie(cookie.clone())
            .set_json(&ar_rec_payload)
            .to_request(),
    )
    .await;
    assert_eq!(ar_replay.status(), StatusCode::OK);
    let ar_rec_voucher_id = ar_rec_body["voucher"]["id"].as_i64().unwrap();

    // Idempotency conflict -> 409 Conflict
    let ar_conflict = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar/receipts")
            .cookie(cookie.clone())
            .set_json(json!({
                "customer_id": cust_id,
                "posting_date": "2026-12-10",
                "amount": "25600000",
                "currency_code": "USD",
                "foreign_amount": "1000",
                "exchange_rate": "25600",
                "cash_account_code": "1122",
                "description": "Thu tien USD ty gia 25500",
                "idempotency_key": "us3-ar-rec-1"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(ar_conflict.status(), StatusCode::CONFLICT);

    // Active allocation blocks voiding invoice (422), until settlement is voided first
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/accounting/vouchers/{ar_inv_id}/void"))
                .cookie(cookie.clone())
                .set_json(json!({ "reason": "Blocked while settlement active" }))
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
                .uri(&format!(
                    "/api/v1/accounting/vouchers/{ar_rec_voucher_id}/void"
                ))
                .cookie(cookie.clone())
                .set_json(json!({ "reason": "Huy phieu thu USD" }))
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
                .uri("/api/v1/treasury/ar/receipts")
                .cookie(cookie.clone())
                .set_json(json!({
                    "customer_id": cust_id,
                    "posting_date": "2026-12-10",
                    "amount": "25500000",
                    "currency_code": "USD",
                    "foreign_amount": "1000",
                    "exchange_rate": "25500",
                    "cash_account_code": "1122",
                    "description": "Thu tien USD ty gia 25500 (lan 2)",
                    "idempotency_key": "us3-ar-rec-2",
                    "allocations": [{ "invoice_voucher_id": ar_inv_id, "amount": "1000", "foreign_amount": "1000" }]
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // 3. Book USD supplier invoice: 1,000 USD @ 25,000 = 25,000,000 VND
    let ap_inv_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-06",
                "description": "Import service 1,000 USD",
                "idempotency_key": "us3-ap-inv-1",
                "lines": [
                    { "account_code": "642", "debit": "25000000", "credit": "0" },
                    { "account_code": "331", "debit": "0", "credit": "25000000" }
                ],
                "ar_ap_subledger": {
                    "partner_type": "SUPPLIER",
                    "partner_id": sup_id,
                    "direction": "INCREASE",
                    "amount": "25000000",
                    "currency_code": "USD",
                    "foreign_amount": "1000",
                    "exchange_rate": "25000"
                }
            }))
            .to_request(),
    )
    .await;
    assert_eq!(ap_inv_res.status(), StatusCode::CREATED);
    let ap_inv_id = test::read_body_json::<Value, _>(ap_inv_res).await["id"]
        .as_i64()
        .unwrap();

    // Partial 400 USD @ 25,200 (80k loss) + Final 600 USD @ 25,500 (300k loss) -> 380,000 total loss on 635
    let ap_pay_1 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ap/payments")
            .cookie(cookie.clone())
            .set_json(json!({
                "supplier_id": sup_id,
                "posting_date": "2026-12-12",
                "amount": "10080000",
                "currency_code": "USD",
                "foreign_amount": "400",
                "exchange_rate": "25200",
                "cash_account_code": "1122",
                "description": "Thanh toan dot 1 400 USD",
                "idempotency_key": "us3-ap-pay-1",
                "allocations": [{ "invoice_voucher_id": ap_inv_id, "amount": "400", "foreign_amount": "400" }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(ap_pay_1.status(), StatusCode::CREATED);
    assert_eq!(
        test::read_body_json::<Value, _>(ap_pay_1).await["fx_loss_635"],
        "80000.0000"
    );

    let ap_pay_2 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ap/payments")
            .cookie(cookie.clone())
            .set_json(json!({
                "supplier_id": sup_id,
                "posting_date": "2026-12-15",
                "amount": "15300000",
                "currency_code": "USD",
                "foreign_amount": "600",
                "exchange_rate": "25500",
                "cash_account_code": "1122",
                "description": "Thanh toan dot 2 600 USD",
                "idempotency_key": "us3-ap-pay-2",
                "allocations": [{ "invoice_voucher_id": ap_inv_id, "amount": "600", "foreign_amount": "600" }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(ap_pay_2.status(), StatusCode::CREATED);
    assert_eq!(
        test::read_body_json::<Value, _>(ap_pay_2).await["fx_loss_635"],
        "300000.0000"
    );

    // Verify GL 131 == 0, 331 == 0, 515 == -500,000 (credit), 635 == 380,000 (debit)
    let gl_131: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l JOIN vouchers v ON v.id = l.voucher_id
         WHERE v.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND l.account_code = '131'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    let gl_331: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l JOIN vouchers v ON v.id = l.voucher_id
         WHERE v.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND l.account_code = '331'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    let gl_515: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.credit - l.debit), 0)
         FROM voucher_lines l JOIN vouchers v ON v.id = l.voucher_id
         WHERE v.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND l.account_code = '515'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    let gl_635: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l JOIN vouchers v ON v.id = l.voucher_id
         WHERE v.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND l.account_code = '635'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();

    assert_eq!(gl_131, Decimal::ZERO);
    assert_eq!(gl_331, Decimal::ZERO);
    assert_eq!(gl_515, Decimal::new(500_000, 0));
    assert_eq!(gl_635, Decimal::new(380_000, 0));
}
