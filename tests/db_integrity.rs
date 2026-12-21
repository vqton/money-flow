//! Live PostgreSQL integration tests for Wave 10.7.1:
//! Option A voucher reversal & partial adjustment, DB immutability triggers,
//! shared period-lock enforcement, transactional close_period, and concurrent first receipt.
//! Run with: `cargo test --test db_integrity -- --ignored --nocapture`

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
async fn wave_10_7_reversal_triggers_period_lock_and_concurrent_receipt() {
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
         VALUES ($1, $2, $3)
         ON CONFLICT (username) DO NOTHING",
    )
    .bind("owner")
    .bind(&pw_hash)
    .bind("Firm Owner")
    .execute(&control_pool)
    .await
    .expect("seed owner");

    let mst = "0300000077";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC WAVE 10.7 TEST CO")
    .bind(&db_name)
    .execute(&control_pool)
    .await
    .expect("seed client");

    // Recreate fresh synthetic client DB so 0001..0007 run cleanly from scratch
    let admin_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect("postgres://dev:123456@127.0.0.1:5432/postgres")
        .await
        .expect("connect admin db");
    let drop_stmt = format!("DROP DATABASE IF EXISTS \"{db_name}\" WITH (FORCE)");
    sqlx::query(&drop_stmt)
        .execute(&admin_pool)
        .await
        .expect("drop synthetic db");
    let create_stmt = format!("CREATE DATABASE \"{db_name}\" ENCODING 'UTF8'");
    sqlx::query(&create_stmt)
        .execute(&admin_pool)
        .await
        .expect("create synthetic db");

    let client_url = format!("postgres://dev:123456@127.0.0.1:5432/{db_name}");
    let client_pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&client_url)
        .await
        .expect("connect client db");
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .expect("run 0001..0007 client migrations");

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, 'SYNTHETIC WAVE 10.7 TEST CO', 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .expect("insert company_profile");

    // Login & switch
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

    // Seed COA + open period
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

    // 1. Post original voucher + linked AR/AP subledger row, then full reversal
    let post_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-10",
                "description": "Ghi nhan doanh thu/cong no",
                "idempotency_key": "w107-orig-001",
                "lines": [
                    { "account_code": "131", "debit": "1000000", "credit": "0" },
                    { "account_code": "5111", "debit": "0", "credit": "1000000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(post_resp.status(), StatusCode::CREATED);
    let orig: Value = test::read_body_json(post_resp).await;
    let orig_id = orig["id"].as_i64().unwrap();

    sqlx::query(
        "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
         VALUES ($1, 'CUSTOMER', 1, $2, '2026-12-10', 1000000, 'INCREASE')",
    )
    .bind(mst)
    .bind(orig_id)
    .execute(&client_pool)
    .await
    .expect("insert ar_ap_ledger");

    let rev_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/accounting/vouchers/{orig_id}/void"))
            .cookie(cookie.clone())
            .set_json(json!({ "reason": "Huy theo bien ban" }))
            .to_request(),
    )
    .await;
    assert_eq!(rev_resp.status(), StatusCode::OK);
    let rev_body: Value = test::read_body_json(rev_resp).await;
    assert_eq!(rev_body["status"], "REVERSED");
    let rev_id = rev_body["reversal_voucher_id"].as_i64().unwrap();

    // Repeated reversal must be rejected
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/accounting/vouchers/{orig_id}/void"))
                .cookie(cookie.clone())
                .set_json(json!({ "reason": "Duplicate void" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Trial balance includes BOTH Original (REVERSED) + Reversal (POSTED) -> net = 0
    let tb_resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/gl/trial-balance?period_code=2026-12")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(tb_resp.status(), StatusCode::OK);
    let tb: Vec<Value> = test::read_body_json(tb_resp).await;
    for row in &tb {
        assert_eq!(row["total_debit"], row["total_credit"]);
    }

    // AR/AP subledger nets to 0
    let ar_net: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(CASE WHEN direction = 'INCREASE' THEN amount ELSE -amount END), 0)
         FROM ar_ap_ledger WHERE company_id = $1",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(ar_net, Decimal::ZERO);

    // 2. Partial adjustment voucher
    let v2_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-12",
                "description": "Chi phi ban dau",
                "idempotency_key": "w107-v2-001",
                "lines": [
                    { "account_code": "642", "debit": "500000", "credit": "0" },
                    { "account_code": "1111", "debit": "0", "credit": "500000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(v2_resp.status(), StatusCode::CREATED);
    let v2: Value = test::read_body_json(v2_resp).await;
    let v2_id = v2["id"].as_i64().unwrap();

    let adj_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/accounting/vouchers/{v2_id}/adjust"))
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-13",
                "description": "Dieu chinh bo sung chi phi",
                "reason": "Bo sung chenh lech",
                "idempotency_key": "w107-adj-001",
                "lines": [
                    { "account_code": "642", "debit": "200000", "credit": "0" },
                    { "account_code": "1111", "debit": "0", "credit": "200000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(adj_resp.status(), StatusCode::CREATED);

    // /adjust idempotent replay -> 200 OK, different payload -> 409 Conflict
    let adj_replay = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/accounting/vouchers/{v2_id}/adjust"))
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-13",
                "description": "Dieu chinh bo sung chi phi",
                "reason": "Bo sung chenh lech",
                "idempotency_key": "w107-adj-001",
                "lines": [
                    { "account_code": "642", "debit": "200000", "credit": "0" },
                    { "account_code": "1111", "debit": "0", "credit": "200000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(adj_replay.status(), StatusCode::OK);

    let adj_conflict = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/accounting/vouchers/{v2_id}/adjust"))
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-13",
                "description": "Different adjustment payload",
                "reason": "Bo sung chenh lech",
                "idempotency_key": "w107-adj-001",
                "lines": [
                    { "account_code": "642", "debit": "300000", "credit": "0" },
                    { "account_code": "1111", "debit": "0", "credit": "300000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(adj_conflict.status(), StatusCode::CONFLICT);

    // 3. Database immutability triggers reject direct SQL mutations
    assert!(
        sqlx::query("UPDATE audit_logs SET action = 'TAMPERED'")
            .execute(&client_pool)
            .await
            .is_err()
    );
    assert!(
        sqlx::query("DELETE FROM audit_logs")
            .execute(&client_pool)
            .await
            .is_err()
    );
    assert!(
        sqlx::query("UPDATE voucher_lines SET debit = 999")
            .execute(&client_pool)
            .await
            .is_err()
    );
    assert!(
        sqlx::query("DELETE FROM voucher_lines")
            .execute(&client_pool)
            .await
            .is_err()
    );
    assert!(
        sqlx::query("DELETE FROM vouchers WHERE id = $1")
            .bind(orig_id)
            .execute(&client_pool)
            .await
            .is_err()
    );
    assert!(
        sqlx::query("UPDATE vouchers SET description = 'Tampered' WHERE id = $1")
            .bind(v2_id)
            .execute(&client_pool)
            .await
            .is_err()
    );
    // Unauthorized direct status change to REVERSED without FULL_REVERSAL row fails
    assert!(
        sqlx::query("UPDATE vouchers SET status = 'REVERSED' WHERE id = $1")
            .bind(v2_id)
            .execute(&client_pool)
            .await
            .is_err()
    );
    // Terminal REVERSED cannot revert to POSTED
    assert!(
        sqlx::query("UPDATE vouchers SET status = 'POSTED' WHERE id = $1")
            .bind(orig_id)
            .execute(&client_pool)
            .await
            .is_err()
    );
    // Reversal voucher itself is immutable
    assert!(
        sqlx::query("UPDATE vouchers SET description = 'Tampered' WHERE id = $1")
            .bind(rev_id)
            .execute(&client_pool)
            .await
            .is_err()
    );

    // 4. Concurrent first goods receipt (W107-04) + period-lock enforcement (W107-02, W107-03)
    let wh_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "KHO1", "name": "Kho 1" }))
            .to_request(),
    )
    .await;
    let wh: Value = test::read_body_json(wh_resp).await;
    let wh_id = wh["id"].as_i64().unwrap();

    let item_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "SP1", "name": "San pham 1", "uom": "CAI" }))
            .to_request(),
    )
    .await;
    let item: Value = test::read_body_json(item_resp).await;
    let item_id = item["id"].as_i64().unwrap();

    let (r1, r2) = tokio::join!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/receipts")
                .cookie(cookie.clone())
                .set_json(json!({ "warehouse_id": wh_id, "item_id": item_id, "movement_date": "2026-12-15", "qty": "10", "unit_cost": "1000" }))
                .to_request(),
        ),
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/receipts")
                .cookie(cookie.clone())
                .set_json(json!({ "warehouse_id": wh_id, "item_id": item_id, "movement_date": "2026-12-15", "qty": "5", "unit_cost": "2000" }))
                .to_request(),
        )
    );
    assert_eq!(r1.status(), StatusCode::CREATED);
    assert_eq!(r2.status(), StatusCode::CREATED);

    let (qty_on_hand, total_value): (Decimal, Decimal) = sqlx::query_as(
        "SELECT qty_on_hand, total_value FROM inventory_balances WHERE company_id = $1 AND warehouse_id = $2 AND item_id = $3",
    )
    .bind(mst)
    .bind(wh_id)
    .bind(item_id)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(qty_on_hand, Decimal::new(15, 0));
    assert_eq!(total_value, Decimal::new(20000, 0));

    // Project setup for W107-02
    let proj_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/construction/projects")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "PRJ1", "name": "Du an 1", "contract_value": "10000000" }))
            .to_request(),
    )
    .await;
    let proj: Value = test::read_body_json(proj_resp).await;
    let proj_id = proj["id"].as_i64().unwrap();

    // Missing period rejected (422)
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/receipts")
                .cookie(cookie.clone())
                .set_json(json!({ "warehouse_id": wh_id, "item_id": item_id, "movement_date": "2027-01-05", "qty": "1", "unit_cost": "1000" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Reconcile standalone receipt (20,000) to GL 156 and run periodic costing so 2026-12 is ready to close
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/vouchers")
                .cookie(cookie.clone())
                .set_json(json!({
                    "posting_date": "2026-12-15",
                    "description": "GL recognition for standalone receipts",
                    "idempotency_key": "w107-inv-gl-sync",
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

    // Transactional close_period + audit_logs + repeated close rejected (W107-03)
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
                .uri("/api/v1/accounting/periods/2026-12/close")
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let close_audits: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_logs WHERE company_id = $1 AND action = 'CLOSE_PERIOD' AND entity_id = '2026-12'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(close_audits, 1);

    // Closed period blocks trading receipt, trading issue, and project cost (W107-02)
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/trading/receipts")
                .cookie(cookie.clone())
                .set_json(json!({ "warehouse_id": wh_id, "item_id": item_id, "movement_date": "2026-12-20", "qty": "1", "unit_cost": "1000" }))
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
                .uri("/api/v1/trading/issues")
                .cookie(cookie.clone())
                .set_json(json!({ "warehouse_id": wh_id, "item_id": item_id, "movement_date": "2026-12-20", "qty": "1" }))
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
                .uri(&format!("/api/v1/construction/projects/{proj_id}/costs"))
                .cookie(cookie.clone())
                .set_json(
                    json!({ "cost_type": "MATERIAL", "amount": "50000", "cost_date": "2026-12-20" })
                )
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn wave_10_7_2_subledger_reversal_safety() {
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

    let mst = "0300000078";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC W1072 SAFETY CO")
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
        .max_connections(2)
        .connect(&client_url)
        .await
        .expect("connect client db");
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .expect("run migrations");

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, 'SYNTHETIC W1072 SAFETY CO', 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    // Seed extra WIP account 154 in COA
    sqlx::query(
        "INSERT INTO chart_of_accounts (account_code, company_id, name_vi, normal_balance, is_active)
         VALUES ('154', $1, 'Chi phi SXKD do dang', 'DEBIT', TRUE)",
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
    let cookie = login_resp
        .response()
        .cookies()
        .next()
        .expect("cookie")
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

    // 1. Inventory-linked voucher (Dr 156 / Cr 331) + AR/AP row -> full reversal must be REJECTED
    let inv_v: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-10",
                "description": "Nhap kho hang hoa",
                "idempotency_key": "w1072-inv-001",
                "lines": [
                    { "account_code": "156", "debit": "500000", "credit": "0" },
                    { "account_code": "331", "debit": "0", "credit": "500000" }
                ]
            }))
            .to_request(),
    )
    .await;
    let inv_id = inv_v["id"].as_i64().unwrap();
    sqlx::query(
        "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
         VALUES ($1, 'SUPPLIER', 1, $2, '2026-12-10', 500000, 'INCREASE')",
    )
    .bind(mst)
    .bind(inv_id)
    .execute(&client_pool)
    .await
    .unwrap();

    let inv_rev = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/accounting/vouchers/{inv_id}/void"))
            .cookie(cookie.clone())
            .set_json(json!({ "reason": "Attempt unsafe inventory void" }))
            .to_request(),
    )
    .await;
    assert_eq!(inv_rev.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let inv_err: Value = test::read_body_json(inv_rev).await;
    assert!(
        inv_err["message"]
            .as_str()
            .unwrap()
            .contains("UNSUPPORTED_REVERSAL_INVENTORY")
    );

    // 2. Project-cost/WIP-linked voucher (Dr 154 / Cr 1111) -> full reversal must be REJECTED
    let wip_v: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-11",
                "description": "Chi phi do dang cong trinh",
                "idempotency_key": "w1072-wip-001",
                "lines": [
                    { "account_code": "154", "debit": "300000", "credit": "0" },
                    { "account_code": "1111", "debit": "0", "credit": "300000" }
                ]
            }))
            .to_request(),
    )
    .await;
    let wip_id = wip_v["id"].as_i64().unwrap();

    let wip_rev = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/accounting/vouchers/{wip_id}/void"))
            .cookie(cookie.clone())
            .set_json(json!({ "reason": "Attempt unsafe WIP void" }))
            .to_request(),
    )
    .await;
    assert_eq!(wip_rev.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let wip_err: Value = test::read_body_json(wip_rev).await;
    assert!(
        wip_err["message"]
            .as_str()
            .unwrap()
            .contains("UNSUPPORTED_REVERSAL_PROJECT_COST")
    );

    // Verify neither original changed, no contra voucher created, no partial audit/ar_ap created
    let orig_statuses: Vec<(i64, String)> = sqlx::query_as(
        "SELECT id, status FROM vouchers WHERE company_id = $1 AND id IN ($2, $3) ORDER BY id",
    )
    .bind(mst)
    .bind(inv_id)
    .bind(wip_id)
    .fetch_all(&client_pool)
    .await
    .unwrap();
    assert_eq!(orig_statuses.len(), 2);
    assert!(orig_statuses.iter().all(|(_, s)| s == "POSTED"));

    let contra_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM vouchers WHERE company_id = $1 AND reversal_of_voucher_id IN ($2, $3)",
    )
    .bind(mst)
    .bind(inv_id)
    .bind(wip_id)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(contra_count, 0);

    let rev_audit_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_logs WHERE company_id = $1 AND action = 'REVERSE_VOUCHER'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(rev_audit_count, 0);

    let ar_ap_rows: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM ar_ap_ledger WHERE company_id = $1")
            .bind(mst)
            .fetch_one(&client_pool)
            .await
            .unwrap();
    assert_eq!(ar_ap_rows, 1);

    // 3. Supported AR/AP reversal (Dr 131 / Cr 5111) still works & duplicate reversal rejected
    let ar_v: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-12",
                "description": "Ban hang thu sau",
                "idempotency_key": "w1072-ar-001",
                "lines": [
                    { "account_code": "131", "debit": "400000", "credit": "0" },
                    { "account_code": "5111", "debit": "0", "credit": "400000" }
                ]
            }))
            .to_request(),
    )
    .await;
    let ar_id = ar_v["id"].as_i64().unwrap();
    sqlx::query(
        "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
         VALUES ($1, 'CUSTOMER', 1, $2, '2026-12-12', 400000, 'INCREASE')",
    )
    .bind(mst)
    .bind(ar_id)
    .execute(&client_pool)
    .await
    .unwrap();

    let ar_rev = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/accounting/vouchers/{ar_id}/void"))
            .cookie(cookie.clone())
            .set_json(json!({ "reason": "Supported AR reversal" }))
            .to_request(),
    )
    .await;
    assert_eq!(ar_rev.status(), StatusCode::OK);
    let ar_rev_body: Value = test::read_body_json(ar_rev).await;
    let ar_rev_id = ar_rev_body["reversal_voucher_id"].as_i64().unwrap();

    // Reversing a FULL_REVERSAL voucher itself must be rejected
    let rev_of_rev = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/accounting/vouchers/{ar_rev_id}/void"))
            .cookie(cookie.clone())
            .set_json(json!({ "reason": "Attempt reverse of reversal" }))
            .to_request(),
    )
    .await;
    assert_eq!(rev_of_rev.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let dup_rev = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/accounting/vouchers/{ar_id}/void"))
            .cookie(cookie.clone())
            .set_json(json!({ "reason": "Duplicate reversal" }))
            .to_request(),
    )
    .await;
    assert_eq!(dup_rev.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn wave_10_7_2_upgrade_migration_0001_0006_to_0007() {
    let mst = "0300000079";
    let db_name = format!("accounting_client_{mst}");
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
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&client_url)
        .await
        .expect("connect client db");

    // 1. Apply ONLY migrations 0001..0006
    let mut pre_migrator = sqlx::migrate!("./migrations/client");
    let pre_only: Vec<_> = pre_migrator
        .migrations
        .iter()
        .filter(|m| m.version <= 6)
        .cloned()
        .collect();
    pre_migrator.migrations = std::borrow::Cow::Owned(pre_only);
    pre_migrator.run(&pool).await.expect("run 0001..0006");

    // 2. Insert representative historical data across all tables
    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, 'LEGACY CO', 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
         VALUES ($1, '2026-11', '2026-11-01', '2026-11-30', FALSE)",
    )
    .bind(mst)
    .execute(&pool)
    .await
    .unwrap();
    for (code, name, nb) in [
        ("1111", "Tien mat", "DEBIT"),
        ("131", "Phai thu KH", "DEBIT"),
        ("5111", "Doanh thu", "CREDIT"),
    ] {
        sqlx::query(
            "INSERT INTO chart_of_accounts (account_code, company_id, name_vi, normal_balance, is_active)
             VALUES ($1, $2, $3, $4, TRUE)",
        )
        .bind(code)
        .bind(mst)
        .bind(name)
        .bind(nb)
        .execute(&pool)
        .await
        .unwrap();
    }
    let cust_id: i64 = sqlx::query_scalar(
        "INSERT INTO customers (company_id, code, name, tax_code)
         VALUES ($1, 'KH01', 'Khach A', '0311111111') RETURNING id",
    )
    .bind(mst)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO suppliers (company_id, code, name, tax_code)
         VALUES ($1, 'NCC01', 'Nha cung cap A', '0322222222')",
    )
    .bind(mst)
    .execute(&pool)
    .await
    .unwrap();
    let v_id: i64 = sqlx::query_scalar(
        "INSERT INTO vouchers (company_id, voucher_number, posting_date, period_code, description, status, idempotency_key, created_by)
         VALUES ($1, 'JV-202611-000001', '2026-11-15', '2026-11', 'Legacy sale', 'POSTED', 'legacy-001', 1) RETURNING id",
    )
    .bind(mst)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO voucher_lines (voucher_id, company_id, line_no, account_code, debit, credit)
         VALUES ($1, $2, 1, '131', 100000, 0), ($1, $2, 2, '5111', 0, 100000)",
    )
    .bind(v_id)
    .bind(mst)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
         VALUES ($1, 'CUSTOMER', $2, $3, '2026-11-15', 100000, 'INCREASE')",
    )
    .bind(mst)
    .bind(cust_id)
    .bind(v_id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id)
         VALUES ($1, 1, 'CREATE_VOUCHER', 'voucher', $2)",
    )
    .bind(mst)
    .bind(v_id.to_string())
    .execute(&pool)
    .await
    .unwrap();
    let wh_id: i64 = sqlx::query_scalar(
        "INSERT INTO warehouses (company_id, code, name) VALUES ($1, 'K1', 'Kho 1') RETURNING id",
    )
    .bind(mst)
    .fetch_one(&pool)
    .await
    .unwrap();
    let item_id: i64 = sqlx::query_scalar(
        "INSERT INTO items (company_id, sku, name, uom) VALUES ($1, 'SP1', 'Hang 1', 'CAI') RETURNING id",
    )
    .bind(mst)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO inventory_balances (company_id, warehouse_id, item_id, qty_on_hand, total_value)
         VALUES ($1, $2, $3, 10, 50000)",
    )
    .bind(mst)
    .bind(wh_id)
    .bind(item_id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost)
         VALUES ($1, $2, $3, 'RECEIPT', '2026-11-10', 10, 5000, 50000)",
    )
    .bind(mst)
    .bind(wh_id)
    .bind(item_id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO documents (company_id, doc_type, file_name, sha256_hex, linked_voucher_id, uploaded_by)
         VALUES ($1, 'INVOICE', 'legacy.pdf', $2, $3, 1)",
    )
    .bind(mst)
    .bind("a".repeat(64))
    .bind(v_id)
    .execute(&pool)
    .await
    .unwrap();

    // 3. Upgrade by applying full migrator (runs 0007)
    sqlx::migrate!("./migrations/client")
        .run(&pool)
        .await
        .expect("upgrade to 0007");

    // 4. Verify 0007 recorded exactly once
    let mig7_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM _sqlx_migrations WHERE version = 7 AND success = TRUE",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(mig7_count, 1);

    // 5. Verify historical rows survived intact
    let v_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vouchers WHERE company_id = $1")
        .bind(mst)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(v_count, 1);
    let vl_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM voucher_lines WHERE company_id = $1")
            .bind(mst)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(vl_count, 2);

    // 6. Verify triggers & constraints exist and reject invalid new writes
    let trg_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pg_trigger WHERE tgname IN ('trg_audit_logs_immutable', 'trg_voucher_lines_immutable', 'trg_vouchers_immutable')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(trg_count, 3);

    assert!(
        sqlx::query("UPDATE audit_logs SET action = 'TAMPER'")
            .execute(&pool)
            .await
            .is_err()
    );
    assert!(
        sqlx::query("DELETE FROM voucher_lines")
            .execute(&pool)
            .await
            .is_err()
    );
    assert!(
        sqlx::query(
            "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
             VALUES ($1, '2026-12', '2026-12-31', '2026-12-01', FALSE)",
        )
        .bind(mst)
        .execute(&pool)
        .await
        .is_err()
    );

    // 7. Verify valid new writes still work after upgrade
    let v2_id: i64 = sqlx::query_scalar(
        "INSERT INTO vouchers (company_id, voucher_number, posting_date, period_code, description, status, idempotency_key, created_by)
         VALUES ($1, 'JV-202611-000002', '2026-11-20', '2026-11', 'Post-upgrade', 'POSTED', 'post-upg-001', 1) RETURNING id",
    )
    .bind(mst)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(v2_id > v_id);

    sqlx::query(&format!(
        r#"DROP DATABASE IF EXISTS "{db_name}" WITH (FORCE)"#
    ))
    .execute(&admin_pool)
    .await
    .expect("cleanup disposable db");
}
