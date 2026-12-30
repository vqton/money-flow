//! Live PostgreSQL integration tests for UOM PATCH lifecycle and daily Exchange Rates.
//! Run with: `cargo test --test master_setup_integration -- --ignored --nocapture`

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
async fn uom_patch_and_exchange_rates_roundtrip() {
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

    // 1. Unauthenticated requests -> 401
    let unauth_uom = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri("/api/v1/accounting/uoms/1")
            .set_json(json!({ "is_active": false }))
            .to_request(),
    )
    .await;
    assert_eq!(unauth_uom.status(), StatusCode::UNAUTHORIZED);

    let unauth_fx = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/exchange-rates")
            .to_request(),
    )
    .await;
    assert_eq!(unauth_fx.status(), StatusCode::UNAUTHORIZED);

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
    .expect("seed owner");

    let mst = "0300000334";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC MASTER SETUP CO")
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
        .expect("run client migrations");

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, 'SYNTHETIC MASTER SETUP CO', 'TT99_2025', 1, 'VND')",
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

    // 3. Create UOM -> PATCH rename + deactivate -> audit_logs
    let create_uom = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/uoms")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "THUNG", "name": "Thung 24" }))
            .to_request(),
    )
    .await;
    assert_eq!(create_uom.status(), StatusCode::CREATED);
    let uom: Value = test::read_body_json(create_uom).await;
    let uom_id = uom["id"].as_i64().unwrap();

    let dup_uom = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/uoms")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "THUNG", "name": "Duplicate" }))
            .to_request(),
    )
    .await;
    assert_eq!(dup_uom.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let empty_patch = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri(&format!("/api/v1/accounting/uoms/{uom_id}"))
            .cookie(cookie.clone())
            .set_json(json!({}))
            .to_request(),
    )
    .await;
    assert_eq!(empty_patch.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let blank_patch = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri(&format!("/api/v1/accounting/uoms/{uom_id}"))
            .cookie(cookie.clone())
            .set_json(json!({ "name": "   " }))
            .to_request(),
    )
    .await;
    assert_eq!(blank_patch.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let missing_patch = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri("/api/v1/accounting/uoms/999999")
            .cookie(cookie.clone())
            .set_json(json!({ "is_active": false }))
            .to_request(),
    )
    .await;
    assert_eq!(missing_patch.status(), StatusCode::NOT_FOUND);

    let patch_uom = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri(&format!("/api/v1/accounting/uoms/{uom_id}"))
            .cookie(cookie.clone())
            .set_json(json!({ "name": "Thung 24 lon", "is_active": false }))
            .to_request(),
    )
    .await;
    assert_eq!(patch_uom.status(), StatusCode::OK);
    let patched: Value = test::read_body_json(patch_uom).await;
    assert_eq!(patched["name"].as_str(), Some("Thung 24 lon"));
    assert_eq!(patched["is_active"].as_bool(), Some(false));

    let uom_audit_cnt: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_logs WHERE company_id = $1 AND action = 'UPDATE_UOM' AND entity_id = $2",
    )
    .bind(mst)
    .bind(uom_id.to_string())
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(uom_audit_cnt, 1);

    // 4. Exchange rate invalid -> 422; upsert -> 201 & overwrites same date cleanly
    let bad_fx = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/exchange-rates")
            .cookie(cookie.clone())
            .set_json(json!({ "currency_code": "USD", "rate_date": "2026-12-30", "rate": "0" }))
            .to_request(),
    )
    .await;
    assert_eq!(bad_fx.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let fx1 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/exchange-rates")
            .cookie(cookie.clone())
            .set_json(json!({ "currency_code": "USD", "rate_date": "2026-12-30", "rate": "25450" }))
            .to_request(),
    )
    .await;
    assert_eq!(fx1.status(), StatusCode::CREATED);

    let fx2 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/exchange-rates")
            .cookie(cookie.clone())
            .set_json(json!({ "currency_code": "USD", "rate_date": "2026-12-30", "rate": "25480" }))
            .to_request(),
    )
    .await;
    assert_eq!(fx2.status(), StatusCode::CREATED);

    let list_fx = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/exchange-rates")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(list_fx.status(), StatusCode::OK);
    let rates: Vec<Value> = test::read_body_json(list_fx).await;
    assert_eq!(rates.len(), 1);
    assert_eq!(rates[0]["rate"].as_str(), Some("25480.0000"));
}
