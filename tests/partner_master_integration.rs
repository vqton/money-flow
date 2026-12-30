//! Live PostgreSQL integration tests for extended Customer & Supplier master details + PATCH.
//! Run with: `cargo test --test partner_master_integration -- --ignored --nocapture`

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
async fn partner_master_create_patch_and_validation_roundtrip() {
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

    // 1. Unauthenticated PATCH must return 401
    let unauth = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri("/api/v1/treasury/customers/1")
            .set_json(json!({ "code": "KH1", "name": "Test" }))
            .to_request(),
    )
    .await;
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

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

    let mst = "0300000333";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC PARTNER MASTER CO")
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
         VALUES ($1, 'SYNTHETIC PARTNER MASTER CO', 'TT99_2025', 1, 'VND')",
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

    // 3. Create extended customer -> 201 Created
    let create_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/customers")
            .cookie(cookie.clone())
            .set_json(json!({
                "code": "KH_CASSO",
                "name": "CONG TY TNHH CASSO",
                "tax_code": "0316794479",
                "short_name": "CASSO",
                "province": "Thành phố Hồ Chí Minh",
                "ward_street": "Phường Linh Trung, TP. Thủ Đức",
                "payment_term_days": 30,
                "credit_limit": "500000000",
                "email": "hd@casso.vn"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(create_resp.status(), StatusCode::CREATED);
    let created: Value = test::read_body_json(create_resp).await;
    let cust_id = created["id"].as_i64().unwrap();
    assert_eq!(created["province"].as_str(), Some("Thành phố Hồ Chí Minh"));
    assert_eq!(created["payment_term_days"].as_i64(), Some(30));

    // 4. PATCH customer -> 200 OK + audit_logs
    let patch_resp = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri(&format!("/api/v1/treasury/customers/{cust_id}"))
            .cookie(cookie.clone())
            .set_json(json!({
                "code": "KH_CASSO",
                "name": "CONG TY TNHH CASSO",
                "tax_code": "0316794479",
                "province": "Thành phố Hồ Chí Minh",
                "ward_street": "Phường Linh Trung, TP. Thủ Đức",
                "payment_term_days": 45,
                "credit_limit": "750000000",
                "phone": "0901234567",
                "email": "ketoan@casso.vn"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(patch_resp.status(), StatusCode::OK);
    let patched: Value = test::read_body_json(patch_resp).await;
    assert_eq!(patched["payment_term_days"].as_i64(), Some(45));
    assert_eq!(patched["email"].as_str(), Some("ketoan@casso.vn"));

    let audit_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_logs
         WHERE company_id = $1 AND entity_type = 'customers' AND entity_id = $2
           AND action IN ('CREATE_CUSTOMER', 'UPDATE_CUSTOMER')",
    )
    .bind(mst)
    .bind(cust_id.to_string())
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(audit_count, 2);

    // 5. Negative credit_limit -> 422, missing ID -> 404
    let neg_resp = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri(&format!("/api/v1/treasury/customers/{cust_id}"))
            .cookie(cookie.clone())
            .set_json(json!({
                "code": "KH_CASSO",
                "name": "CONG TY TNHH CASSO",
                "credit_limit": "-10"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(neg_resp.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let missing_resp = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri("/api/v1/treasury/suppliers/999999")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "NCC_X", "name": "Missing" }))
            .to_request(),
    )
    .await;
    assert_eq!(missing_resp.status(), StatusCode::NOT_FOUND);
}
