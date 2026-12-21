//! Live PostgreSQL HTTP contract tests for Wave 10.6 aligned endpoints.
//! Run with: `cargo test --test contract_alignment -- --ignored --nocapture`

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
async fn wave_10_6_canonical_contracts_roundtrip() {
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

    // 1. Unauthenticated GET and POST requests must return 401
    for (method, uri) in [
        ("GET", "/api/v1/accounting/company"),
        ("GET", "/api/v1/accounting/accounts"),
        ("GET", "/api/v1/accounting/periods"),
        ("GET", "/api/v1/treasury/customers"),
        ("GET", "/api/v1/treasury/suppliers"),
        ("GET", "/api/v1/trading/items"),
        ("GET", "/api/v1/trading/warehouses"),
        ("GET", "/api/v1/accounting/vouchers"),
        ("GET", "/api/v1/accounting/gl/trial-balance"),
        ("POST", "/api/v1/accounting/vouchers"),
        ("POST", "/api/v1/treasury/customers"),
        ("POST", "/api/v1/treasury/suppliers"),
        ("POST", "/api/v1/trading/items"),
        ("POST", "/api/v1/trading/warehouses"),
        ("POST", "/api/v1/accounting/periods"),
    ] {
        let req = match method {
            "GET" => test::TestRequest::get().uri(uri).to_request(),
            _ => test::TestRequest::post()
                .uri(uri)
                .set_json(json!({}))
                .to_request(),
        };
        let resp = test::call_service(&app, req).await;
        assert_eq!(
            resp.status(),
            StatusCode::UNAUTHORIZED,
            "expected 401 for {method} {uri}"
        );
    }

    // 2. Seed synthetic owner & active client DB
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

    let mst = "0300000066";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC CONTRACT TEST CO")
    .bind(&db_name)
    .execute(&control_pool)
    .await
    .expect("seed client");

    let admin_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect("postgres://dev:123456@127.0.0.1:5432/postgres")
        .await
        .expect("connect admin db");
    let exists: Option<i32> = sqlx::query_scalar("SELECT 1 FROM pg_database WHERE datname = $1")
        .bind(&db_name)
        .fetch_optional(&admin_pool)
        .await
        .expect("check db");
    if exists.is_none() {
        let stmt = format!("CREATE DATABASE \"{db_name}\"");
        sqlx::query(&stmt)
            .execute(&admin_pool)
            .await
            .expect("create db");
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

    // Clean synthetic rows before running
    for tbl in [
        "voucher_lines",
        "vouchers",
        "accounting_periods",
        "items",
        "warehouses",
        "customers",
        "suppliers",
        "chart_of_accounts",
        "company_profile",
    ] {
        let q = format!("DELETE FROM {tbl} WHERE company_id = $1");
        sqlx::query(&q)
            .bind(mst)
            .execute(&client_pool)
            .await
            .expect("clean");
    }

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, 'SYNTHETIC CONTRACT TEST CO', 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .expect("insert company_profile");

    // Login and switch client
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

    // 3. Seed COA, create open period, and verify Setup routes
    let seed_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/accounts/seed")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(seed_resp.status(), StatusCode::OK);

    let company_resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/company")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(company_resp.status(), StatusCode::OK);
    let company_body: Value = test::read_body_json(company_resp).await;
    assert_eq!(company_body["regime_code"], "TT99_2025");

    let period_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/periods")
            .cookie(cookie.clone())
            .set_json(json!({ "period_code": "2026-12", "start_date": "2026-12-01", "end_date": "2026-12-31" }))
            .to_request(),
    )
    .await;
    assert_eq!(period_resp.status(), StatusCode::CREATED);

    // 4. Customers & Suppliers (D-03 separate contracts)
    let cust_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/customers")
            .cookie(cookie.clone())
            .set_json(
                json!({ "code": "KH01", "name": "Khach Hang Test", "tax_code": "0301111111" }),
            )
            .to_request(),
    )
    .await;
    assert_eq!(cust_resp.status(), StatusCode::CREATED);

    let sup_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/suppliers")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "NCC01", "name": "Nha Cung Cap Test", "tax_code": null }))
            .to_request(),
    )
    .await;
    assert_eq!(sup_resp.status(), StatusCode::CREATED);

    // 5. Warehouses & Items
    let wh_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/warehouses")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "KHO01", "name": "Kho Chinh" }))
            .to_request(),
    )
    .await;
    assert_eq!(wh_resp.status(), StatusCode::CREATED);

    let item_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/items")
            .cookie(cookie.clone())
            .set_json(json!({ "sku": "SKU01", "name": "Hang Hoa A", "uom": "CAI", "gl_inventory_account": "156" }))
            .to_request(),
    )
    .await;
    assert_eq!(item_resp.status(), StatusCode::CREATED);

    // 6. Voucher post + idempotent replay + trial balance ?period_code + void
    let idem = "wave106-contract-idem-001";
    let post_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-18",
                "description": "Chi phi test Wave 10.6",
                "idempotency_key": idem,
                "lines": [
                    { "account_code": "642", "debit": "1000000", "credit": "0" },
                    { "account_code": "1111", "debit": "0", "credit": "1000000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(post_resp.status(), StatusCode::CREATED);
    let posted: Value = test::read_body_json(post_resp).await;
    let voucher_id = posted["id"].as_i64().expect("voucher id");
    assert_eq!(posted["status"], "POSTED");

    // 6b. Exact idempotent replay returns 200 OK with same voucher and no duplicate row
    let replay_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-18",
                "description": "Chi phi test Wave 10.6",
                "idempotency_key": idem,
                "lines": [
                    { "account_code": "642", "debit": "1000000", "credit": "0" },
                    { "account_code": "1111", "debit": "0", "credit": "1000000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(replay_resp.status(), StatusCode::OK);
    let replayed: Value = test::read_body_json(replay_resp).await;
    assert_eq!(replayed["id"], voucher_id);
    assert_eq!(replayed["voucher_number"], posted["voucher_number"]);

    // 6c. Reusing idempotency_key with different payload must return 409 Conflict
    let conflict_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-18",
                "description": "Different payload same key",
                "idempotency_key": idem,
                "lines": [
                    { "account_code": "642", "debit": "5000000", "credit": "0" },
                    { "account_code": "1111", "debit": "0", "credit": "5000000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(conflict_resp.status(), StatusCode::CONFLICT);

    // 6c-2. Same key + same payload with reordered JSON keys and equivalent decimal scale replays 200 OK
    let reordered_json = format!(
        r#"{{"lines":[{{"credit":"0","debit":"1000000.00","account_code":"642"}},{{"credit":"1000000.00","account_code":"1111","debit":"0"}}],"idempotency_key":"{idem}","description":"Chi phi test Wave 10.6","posting_date":"2026-12-18"}}"#
    );
    let replay_reordered = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .insert_header(("content-type", "application/json"))
            .set_payload(reordered_json)
            .to_request(),
    )
    .await;
    assert_eq!(replay_reordered.status(), StatusCode::OK);
    let replayed_reordered_body: Value = test::read_body_json(replay_reordered).await;
    assert_eq!(replayed_reordered_body["id"], voucher_id);
    assert_eq!(
        replayed_reordered_body["voucher_number"],
        posted["voucher_number"]
    );

    // 6c-3. Different key + same payload creates a new voucher
    let second_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-18",
                "description": "Chi phi test Wave 10.6",
                "idempotency_key": "wave106-contract-idem-002",
                "lines": [
                    { "account_code": "642", "debit": "1000000", "credit": "0" },
                    { "account_code": "1111", "debit": "0", "credit": "1000000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(second_resp.status(), StatusCode::CREATED);
    let second_voucher: Value = test::read_body_json(second_resp).await;
    assert_ne!(second_voucher["id"], voucher_id);

    let voucher_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM vouchers WHERE company_id = $1 AND idempotency_key = $2",
    )
    .bind(mst)
    .bind(idem)
    .fetch_one(&client_pool)
    .await
    .expect("count vouchers");
    assert_eq!(voucher_count, 1);

    let line_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM voucher_lines WHERE company_id = $1 AND voucher_id = $2",
    )
    .bind(mst)
    .bind(voucher_id)
    .fetch_one(&client_pool)
    .await
    .expect("count voucher lines");
    assert_eq!(line_count, 2);

    // 6d. Unbalanced entry must return 422 Unprocessable Entity
    let unbalanced_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-18",
                "description": "Unbalanced",
                "idempotency_key": "wave106-unbalanced-001",
                "lines": [
                    { "account_code": "642", "debit": "100", "credit": "0" },
                    { "account_code": "1111", "debit": "0", "credit": "90" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(unbalanced_resp.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let tb_resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/gl/trial-balance?period_code=2026-12")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(tb_resp.status(), StatusCode::OK);
    let tb_rows: Vec<Value> = test::read_body_json(tb_resp).await;
    assert_eq!(tb_rows.len(), 2);

    let tb_empty = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/gl/trial-balance?period_code=2025-01")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(tb_empty.status(), StatusCode::OK);
    let tb_empty_rows: Vec<Value> = test::read_body_json(tb_empty).await;
    assert!(tb_empty_rows.is_empty());

    let void_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/accounting/vouchers/{voucher_id}/void"))
            .cookie(cookie.clone())
            .set_json(json!({ "reason": "Huy test Wave 10.6" }))
            .to_request(),
    )
    .await;
    assert_eq!(void_resp.status(), StatusCode::OK);

    // 7. Close period and verify subsequent voucher post returns 422 PERIOD_CLOSED
    let close_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/periods/2026-12/close")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(close_resp.status(), StatusCode::OK);

    let closed_post_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-20",
                "description": "After close",
                "idempotency_key": "wave106-closed-001",
                "lines": [
                    { "account_code": "642", "debit": "100000", "credit": "0" },
                    { "account_code": "1111", "debit": "0", "credit": "100000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(closed_post_resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
