//! Live PostgreSQL HTTP contract tests for `GET /api/v1/accounting/vouchers/{id}`.
//! Run with: `cargo test --test voucher_detail_integration -- --ignored --nocapture`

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
         VALUES ($1, $2, 'Voucher Detail Tester', 'ADMIN', TRUE)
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
async fn get_voucher_detail_returns_lines_vat_meta_and_404() {
    let mst = "0106665554";
    let username = "voucher_detail_admin";
    let (control_pool, cfg) = setup_db(mst, username).await;

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(control_pool.clone()))
            .app_data(web::Data::new(cfg.clone()))
            .configure(configure_routes),
    )
    .await;

    // 1. Unauthenticated -> 401
    let unauth = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/vouchers/1")
            .to_request(),
    )
    .await;
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

    // 2. Login, onboard, provision, activate, switch, seed COA, create period
    let login = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": username, "password": "TestPass@2026" }))
            .to_request(),
    )
    .await;
    assert_eq!(login.status(), StatusCode::OK);
    let cookie = login
        .response()
        .cookies()
        .next()
        .expect("session cookie")
        .into_owned();

    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/firm/clients")
                .cookie(cookie.clone())
                .set_json(json!({
                    "company_id": mst,
                    "legal_name": "Cong ty Detail Test",
                    "regime_code": "TT99_2025",
                    "fiscal_year_start_month": 1,
                    "functional_currency": "VND"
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
                .uri(&format!("/api/v1/firm/clients/{mst}/provision"))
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
                .uri(&format!("/api/v1/firm/clients/{mst}/activate"))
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

    // 3. Post voucher with VAT e-invoice metadata
    let created: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-20",
                "description": "Chi phi tu van",
                "idempotency_key": "vd-test-1",
                "invoice_serial": "1C26TAA",
                "invoice_no": "0000888",
                "invoice_date": "2026-12-20",
                "partner_tax_code": "0301234567",
                "lines": [
                    { "account_code": "642", "debit": "5000000", "credit": "0" },
                    { "account_code": "1331", "debit": "500000", "credit": "0" },
                    { "account_code": "331", "debit": "0", "credit": "5500000" }
                ]
            }))
            .to_request(),
    )
    .await;
    let vid = created["id"].as_i64().expect("voucher id");

    // 4. GET detail -> 200 with 3 lines + VAT metadata
    let detail: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri(&format!("/api/v1/accounting/vouchers/{vid}"))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(detail["id"], vid);
    assert_eq!(detail["invoice_serial"], "1C26TAA");
    assert_eq!(detail["invoice_no"], "0000888");
    assert_eq!(detail["lines"].as_array().map(|a| a.len()), Some(3));
    assert_eq!(detail["lines"][0]["account_code"], "642");

    // 5. Unknown voucher ID -> 404
    let missing = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/vouchers/999999")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}
