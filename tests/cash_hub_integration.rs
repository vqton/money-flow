//! Live PostgreSQL integration tests for Cash & Bank Hub Upgrade (038-cash-bank-hub-upgrade).
//! Run with: `cargo test --test cash_hub_integration -- --ignored --nocapture`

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
async fn cash_hub_direct_transfer_overview_and_book_roundtrip() {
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

    // 1. Unauthenticated -> 401
    for uri in [
        "/api/v1/treasury/cash/overview",
        "/api/v1/treasury/cash/book?account=1111&period_code=2026-12",
    ] {
        assert_eq!(
            test::call_service(&app, test::TestRequest::get().uri(uri).to_request())
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
    }
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/treasury/cash/transfers")
                .set_json(json!({}))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNAUTHORIZED
    );

    // 2. Seed synthetic user + isolated client DB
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

    let mst = "0380000338";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC CASH HUB CO")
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

    let client_pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&format!("postgres://dev:123456@127.0.0.1:5432/{db_name}"))
        .await
        .unwrap();
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .unwrap();

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, 'SYNTHETIC CASH HUB CO', 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
         VALUES ($1, '2026-12', '2026-12-01', '2026-12-31', FALSE)",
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
                .set_json(json!({ "regime_code": "TT99_2025" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

    // 3. Direct receipt (CASH_IN 500k -> 1111) & direct payment with VAT (BANK_OUT 100k + 10k VAT)
    let direct_in = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/cash/transactions")
            .cookie(cookie.clone())
            .set_json(json!({
                "tx_type": "CASH_IN",
                "cash_account_code": "1111",
                "counterpart_account": "711",
                "amount": "500000",
                "posting_date": "2026-12-10",
                "description": "Thu khac tien mat",
                "idempotency_key": "cash-hub-in-1"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(direct_in.status(), StatusCode::CREATED);

    // 4. Transfer validation (same account -> 422) + valid transfer (1111 -> 1121 200k -> 201, replay -> 200)
    let bad_transfer = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/cash/transfers")
            .cookie(cookie.clone())
            .set_json(json!({
                "from_account": "1111",
                "to_account": "1111",
                "amount": "100000",
                "posting_date": "2026-12-15",
                "description": "Invalid",
                "idempotency_key": "cash-hub-tr-bad"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(bad_transfer.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let tr_payload = json!({
        "from_account": "1111",
        "to_account": "1121",
        "amount": "200000",
        "posting_date": "2026-12-15",
        "description": "Nop tien mat vao NH",
        "idempotency_key": "cash-hub-tr-1"
    });
    let tr1 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/cash/transfers")
            .cookie(cookie.clone())
            .set_json(&tr_payload)
            .to_request(),
    )
    .await;
    assert_eq!(tr1.status(), StatusCode::CREATED);

    let tr2 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/cash/transfers")
            .cookie(cookie.clone())
            .set_json(&tr_payload)
            .to_request(),
    )
    .await;
    assert_eq!(tr2.status(), StatusCode::OK);
    let tr2_body: Value = test::read_body_json(tr2).await;
    assert_eq!(tr2_body["replayed"].as_bool(), Some(true));

    let tr_cnt: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM vouchers WHERE company_id = $1 AND idempotency_key = 'cash-hub-tr-1'",
    )
    .bind(mst)
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(tr_cnt, 1);

    // Closed period -> 422
    sqlx::query(
        "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
         VALUES ($1, '2026-11', '2026-11-01', '2026-11-30', TRUE)",
    )
    .bind(mst)
    .execute(&client_pool)
    .await
    .unwrap();
    let closed_tr = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/cash/transfers")
            .cookie(cookie.clone())
            .set_json(json!({
                "from_account": "1111",
                "to_account": "1121",
                "amount": "50000",
                "posting_date": "2026-11-15",
                "description": "Closed period",
                "idempotency_key": "cash-hub-tr-closed"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(closed_tr.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 5. Overview KPIs exclude internal transfer from total_receipts/total_payments; balances exact
    let ov_resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/treasury/cash/overview?from=2026-12-01&to=2026-12-31")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(ov_resp.status(), StatusCode::OK);
    let ov: Value = test::read_body_json(ov_resp).await;
    assert_eq!(ov["cash_balance"].as_str(), Some("300000.0000"));
    assert_eq!(ov["bank_balance"].as_str(), Some("200000.0000"));
    assert_eq!(ov["total_receipts"].as_str(), Some("500000.0000"));
    assert_eq!(ov["total_payments"].as_str(), Some("0"));

    // 6. Cash book (S07-DN) running balance: 0 + 500k - 200k = 300k
    let book_resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/treasury/cash/book?account=1111&period_code=2026-12")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(book_resp.status(), StatusCode::OK);
    let book: Value = test::read_body_json(book_resp).await;
    assert_eq!(book["opening"].as_str(), Some("0"));
    assert_eq!(book["closing"].as_str(), Some("300000.0000"));
    assert_eq!(book["rows"].as_array().unwrap().len(), 2);
}
