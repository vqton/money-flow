//! Live PostgreSQL cross-client HTTP isolation test (F-01).
//! Run with: `cargo test --test client_isolation -- --ignored --nocapture`

use accounting::{
    config::AppConfig,
    configure_routes,
    firm::{
        auth::hash_password,
        db::{connect_control_pool, run_control_migrations},
    },
};
use actix_web::{App, http::StatusCode, test, web};
use serde_json::json;

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn cross_client_http_isolation_and_switch_guards() {
    let cfg = AppConfig::from_env();
    let pool = connect_control_pool(&cfg)
        .await
        .expect("connect accounting_control");
    run_control_migrations(&pool)
        .await
        .expect("run control migrations");

    let pw_hash = hash_password("admin123").expect("hash password");
    sqlx::query(
        "INSERT INTO provider_users (username, password_hash, full_name)
         VALUES ($1, $2, $3)
         ON CONFLICT (username) DO NOTHING",
    )
    .bind("owner")
    .bind(&pw_hash)
    .bind("Firm Owner")
    .execute(&pool)
    .await
    .expect("seed owner");

    // Seed synthetic Client A (ACTIVE), Client B (ACTIVE), Client C (SUSPENDED)
    for (mst, name, status) in [
        ("0300000001", "TEST COMPANY A", "ACTIVE"),
        ("0300000002", "TEST COMPANY B", "ACTIVE"),
        ("0300000003", "TEST COMPANY C SUSPENDED", "SUSPENDED"),
    ] {
        sqlx::query(
            "INSERT INTO client_companies (company_id, legal_name, status, database_name)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (company_id) DO UPDATE SET status = EXCLUDED.status",
        )
        .bind(mst)
        .bind(name)
        .bind(status)
        .bind(format!("accounting_client_{mst}"))
        .execute(&pool)
        .await
        .expect("seed synthetic client");
    }

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(cfg.clone()))
            .configure(configure_routes),
    )
    .await;

    // 1. Unauthenticated request must fail with 401
    let unauth_req = test::TestRequest::get()
        .uri("/api/v1/firm/clients")
        .to_request();
    let unauth_resp = test::call_service(&app, unauth_req).await;
    assert_eq!(unauth_resp.status(), StatusCode::UNAUTHORIZED);

    // 2. Login as owner
    let login_req = test::TestRequest::post()
        .uri("/api/v1/auth/login")
        .set_json(json!({ "username": "owner", "password": "admin123" }))
        .to_request();
    let login_resp = test::call_service(&app, login_req).await;
    assert_eq!(login_resp.status(), StatusCode::OK);
    let session_cookie = login_resp
        .response()
        .cookies()
        .next()
        .expect("session cookie")
        .into_owned();

    // 3. Switch to ACTIVE Client A -> 200 OK
    let switch_a = test::TestRequest::post()
        .uri("/api/v1/firm/clients/0300000001/switch")
        .cookie(session_cookie.clone())
        .to_request();
    let resp_a = test::call_service(&app, switch_a).await;
    assert_eq!(resp_a.status(), StatusCode::OK);

    // 4. Switch to ACTIVE Client B -> 200 OK
    let switch_b = test::TestRequest::post()
        .uri("/api/v1/firm/clients/0300000002/switch")
        .cookie(session_cookie.clone())
        .to_request();
    let resp_b = test::call_service(&app, switch_b).await;
    assert_eq!(resp_b.status(), StatusCode::OK);

    // 5. Switch to SUSPENDED Client C -> must be rejected (422)
    let switch_c = test::TestRequest::post()
        .uri("/api/v1/firm/clients/0300000003/switch")
        .cookie(session_cookie.clone())
        .to_request();
    let resp_c = test::call_service(&app, switch_c).await;
    assert_eq!(resp_c.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 6. Switch to non-existent Client -> must be rejected (404)
    let switch_missing = test::TestRequest::post()
        .uri("/api/v1/firm/clients/9999999999/switch")
        .cookie(session_cookie.clone())
        .to_request();
    let resp_missing = test::call_service(&app, switch_missing).await;
    assert_eq!(resp_missing.status(), StatusCode::NOT_FOUND);

    // 7. Concurrent requests (R-02): fire concurrent GET /api/v1/firm/clients and /api/v1/auth/me
    let req1 = test::TestRequest::get()
        .uri("/api/v1/firm/clients")
        .cookie(session_cookie.clone())
        .to_request();
    let req2 = test::TestRequest::get()
        .uri("/api/v1/auth/me")
        .cookie(session_cookie)
        .to_request();
    let (r1, r2) = tokio::join!(
        test::call_service(&app, req1),
        test::call_service(&app, req2)
    );
    assert_eq!(r1.status(), StatusCode::OK);
    assert_eq!(r2.status(), StatusCode::OK);
}
