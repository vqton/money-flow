//! Live PostgreSQL cross-client HTTP, IDOR, and dual-session concurrency isolation tests (Wave 10.8.1).
//! Run with: `cargo test --test client_isolation -- --ignored --nocapture`

use accounting::{
    config::AppConfig,
    configure_routes,
    firm::{
        auth::hash_password,
        db::{connect_control_pool, run_control_migrations},
    },
};
use actix_web::{App, cookie::SameSite, http::StatusCode, test, web};
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;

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

    // Seed synthetic Client A (ACTIVE), Client B (ACTIVE), Client C (SUSPENDED), Client D (ONBOARDING)
    for (mst, name, status) in [
        ("0300000001", "TEST COMPANY A", "ACTIVE"),
        ("0300000002", "TEST COMPANY B", "ACTIVE"),
        ("0300000003", "TEST COMPANY C SUSPENDED", "SUSPENDED"),
        ("0300000004", "TEST COMPANY D ONBOARDING", "ONBOARDING"),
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

    // Recreate disposable Client A & Client B DBs cleanly
    let admin_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect("postgres://dev:123456@127.0.0.1:5432/postgres")
        .await
        .expect("connect admin db");
    let mut client_pools = Vec::new();
    for (mst, legal_name) in [
        ("0300000001", "TEST COMPANY A"),
        ("0300000002", "TEST COMPANY B"),
    ] {
        let db_name = format!("accounting_client_{mst}");
        sqlx::query(&format!(
            r#"DROP DATABASE IF EXISTS "{db_name}" WITH (FORCE)"#
        ))
        .execute(&admin_pool)
        .await
        .expect("drop client db");
        sqlx::query(&format!(r#"CREATE DATABASE "{db_name}" ENCODING 'UTF8'"#))
            .execute(&admin_pool)
            .await
            .expect("create client db");

        let client_url = format!("postgres://dev:123456@127.0.0.1:5432/{db_name}");
        let cpool = PgPoolOptions::new()
            .max_connections(3)
            .connect(&client_url)
            .await
            .expect("connect client db");
        sqlx::migrate!("./migrations/client")
            .run(&cpool)
            .await
            .expect("migrate client db");
        sqlx::query(
            "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
             VALUES ($1, $2, 'TT99_2025', 1, 'VND')",
        )
        .bind(mst)
        .bind(legal_name)
        .execute(&cpool)
        .await
        .expect("insert company_profile");
        client_pools.push(cpool);
    }

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(cfg.clone()))
            .configure(configure_routes),
    )
    .await;

    // 1. Unauthenticated request must fail with 401
    let unauth_resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/firm/clients")
            .to_request(),
    )
    .await;
    assert_eq!(unauth_resp.status(), StatusCode::UNAUTHORIZED);

    // 2. Login as owner & verify session cookie flags
    let login_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": "owner", "password": "admin123" }))
            .to_request(),
    )
    .await;
    assert_eq!(login_resp.status(), StatusCode::OK);
    let session_cookie = login_resp
        .response()
        .cookies()
        .next()
        .expect("session cookie")
        .into_owned();
    assert_eq!(session_cookie.http_only(), Some(true));
    assert_eq!(session_cookie.same_site(), Some(SameSite::Lax));
    assert_ne!(session_cookie.secure(), Some(true));

    // 3. Switch to ACTIVE Client A -> seed COA/period, create partner KHA01 & voucher VA
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/firm/clients/0300000001/switch")
                .cookie(session_cookie.clone())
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
                .cookie(session_cookie.clone())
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
                .cookie(session_cookie.clone())
                .set_json(json!({ "period_code": "2026-12", "start_date": "2026-12-01", "end_date": "2026-12-31" }))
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
                .uri("/api/v1/treasury/customers")
                .cookie(session_cookie.clone())
                .set_json(json!({ "code": "KHA01", "name": "Khach hang A" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );
    let va_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(session_cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-10",
                "description": "Voucher Client A",
                "idempotency_key": "iso-a-001",
                "lines": [
                    { "account_code": "642", "debit": "100000", "credit": "0" },
                    { "account_code": "1111", "debit": "0", "credit": "100000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(va_resp.status(), StatusCode::CREATED);
    let va: Value = test::read_body_json(va_resp).await;
    let va_id = va["id"].as_i64().unwrap();

    // 4. Switch to ACTIVE Client B -> verify zero Client A data, IDOR blocked, X-Client-Context guard works
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/firm/clients/0300000002/switch")
                .cookie(session_cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

    let b_customers: Vec<Value> = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/treasury/customers")
            .cookie(session_cookie.clone())
            .to_request(),
    )
    .await;
    assert!(
        b_customers.is_empty(),
        "Client B must not see Client A customers"
    );

    let b_vouchers: Vec<Value> = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/vouchers")
            .cookie(session_cookie.clone())
            .to_request(),
    )
    .await;
    assert!(
        b_vouchers.is_empty(),
        "Client B must not see Client A vouchers"
    );

    // Guessed ID from Client A cannot be voided or adjusted from Client B
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/accounting/vouchers/{va_id}/void"))
                .cookie(session_cookie.clone())
                .set_json(json!({ "reason": "IDOR attempt" }))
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
                .uri(&format!("/api/v1/accounting/vouchers/{va_id}/adjust"))
                .cookie(session_cookie.clone())
                .set_json(json!({
                    "posting_date": "2026-12-11",
                    "description": "IDOR adjust",
                    "reason": "IDOR",
                    "idempotency_key": "idor-adj-1",
                    "lines": [
                        { "account_code": "642", "debit": "100", "credit": "0" },
                        { "account_code": "1111", "debit": "0", "credit": "100" }
                    ]
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::NOT_FOUND
    );

    // Multi-tab stale X-Client-Context header (tab still thinks it's on Client A) -> 409 Conflict
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/v1/accounting/vouchers")
                .cookie(session_cookie.clone())
                .insert_header(("X-Client-Context", "0300000001"))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CONFLICT
    );

    // Seed Client B & create Client B's own partner KHB01 and voucher VB
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/accounts/seed")
                .cookie(session_cookie.clone())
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
                .cookie(session_cookie.clone())
                .set_json(json!({ "period_code": "2026-12", "start_date": "2026-12-01", "end_date": "2026-12-31" }))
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
                .uri("/api/v1/treasury/customers")
                .cookie(session_cookie.clone())
                .set_json(json!({ "code": "KHB01", "name": "Khach hang B" }))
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
                .uri("/api/v1/accounting/vouchers")
                .cookie(session_cookie.clone())
                .set_json(json!({
                    "posting_date": "2026-12-10",
                    "description": "Voucher Client B",
                    "idempotency_key": "iso-b-001",
                    "lines": [
                        { "account_code": "642", "debit": "200000", "credit": "0" },
                        { "account_code": "1111", "debit": "0", "credit": "200000" }
                    ]
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // 5. Switch to SUSPENDED Client C -> 422; ONBOARDING Client D -> 422; non-existent -> 404
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/firm/clients/0300000003/switch")
                .cookie(session_cookie.clone())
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
                .uri("/api/v1/firm/clients/0300000004/switch")
                .cookie(session_cookie.clone())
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
                .uri("/api/v1/firm/clients/9999999999/switch")
                .cookie(session_cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::NOT_FOUND
    );

    // 6. Concurrent dual-session isolation: Session A (Client A) vs Session B (Client B)
    let login_a = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": "owner", "password": "admin123" }))
            .to_request(),
    )
    .await;
    let cookie_a = login_a.response().cookies().next().unwrap().into_owned();
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/firm/clients/0300000001/switch")
                .cookie(cookie_a.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

    let (post_a, post_b) = tokio::join!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/vouchers")
                .cookie(cookie_a.clone())
                .insert_header(("X-Client-Context", "0300000001"))
                .set_json(json!({
                    "posting_date": "2026-12-12",
                    "description": "Concurrent A",
                    "idempotency_key": "iso-a-002",
                    "lines": [
                        { "account_code": "642", "debit": "50000", "credit": "0" },
                        { "account_code": "1111", "debit": "0", "credit": "50000" }
                    ]
                }))
                .to_request()
        ),
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/vouchers")
                .cookie(session_cookie.clone())
                .insert_header(("X-Client-Context", "0300000002"))
                .set_json(json!({
                    "posting_date": "2026-12-12",
                    "description": "Concurrent B",
                    "idempotency_key": "iso-b-002",
                    "lines": [
                        { "account_code": "642", "debit": "75000", "credit": "0" },
                        { "account_code": "1111", "debit": "0", "credit": "75000" }
                    ]
                }))
                .to_request()
        )
    );
    assert_eq!(post_a.status(), StatusCode::CREATED);
    assert_eq!(post_b.status(), StatusCode::CREATED);

    let (list_a, list_b): (Vec<Value>, Vec<Value>) = tokio::join!(
        test::call_and_read_body_json(
            &app,
            test::TestRequest::get()
                .uri("/api/v1/accounting/vouchers")
                .cookie(cookie_a)
                .insert_header(("X-Client-Context", "0300000001"))
                .to_request()
        ),
        test::call_and_read_body_json(
            &app,
            test::TestRequest::get()
                .uri("/api/v1/accounting/vouchers")
                .cookie(session_cookie)
                .insert_header(("X-Client-Context", "0300000002"))
                .to_request()
        )
    );
    assert_eq!(list_a.len(), 2);
    assert!(
        list_a
            .iter()
            .all(|v| v["description"].as_str().unwrap().contains("A"))
    );
    assert_eq!(list_b.len(), 2);
    assert!(
        list_b
            .iter()
            .all(|v| v["description"].as_str().unwrap().contains("B"))
    );

    let count_a: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM vouchers WHERE company_id = '0300000001'")
            .fetch_one(&client_pools[0])
            .await
            .unwrap();
    let count_b: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM vouchers WHERE company_id = '0300000002'")
            .fetch_one(&client_pools[1])
            .await
            .unwrap();
    assert_eq!(count_a, 2);
    assert_eq!(count_b, 2);
}
