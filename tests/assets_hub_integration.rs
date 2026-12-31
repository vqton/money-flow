//! Live PostgreSQL integration tests for FA Hub Upgrade (035-fa-hub-upgrade).
//! Run with: `cargo test --test assets_hub_integration -- --ignored --nocapture`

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
async fn fixed_assets_hub_opening_accum_patch_schedule_and_disposal_guard() {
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
    let unauth_detail = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/assets/fixed-assets/1")
            .to_request(),
    )
    .await;
    assert_eq!(unauth_detail.status(), StatusCode::UNAUTHORIZED);

    let unauth_patch = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri("/api/v1/assets/fixed-assets/1")
            .set_json(json!({ "name": "Test" }))
            .to_request(),
    )
    .await;
    assert_eq!(unauth_patch.status(), StatusCode::UNAUTHORIZED);

    let unauth_sched = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/assets/depreciation-schedule")
            .to_request(),
    )
    .await;
    assert_eq!(unauth_sched.status(), StatusCode::UNAUTHORIZED);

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

    let mst = "0350000335";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC FA HUB CO")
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
         VALUES ($1, 'SYNTHETIC FA HUB CO', 'TT99_2025', 1, 'VND')",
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

    // 3. Opening accumulated validation -> 422 when > original_cost or < 0; 201 when valid
    let bad_open = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/assets/fixed-assets")
            .cookie(cookie.clone())
            .set_json(json!({
                "code": "TSBAD",
                "name": "Invalid Opening",
                "original_cost": "120000000",
                "opening_accumulated_depreciation": "130000000",
                "useful_life_months": 24,
                "start_date": "2026-01-01"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(bad_open.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let created_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/assets/fixed-assets")
            .cookie(cookie.clone())
            .set_json(json!({
                "code": "TS001",
                "name": "Xe tai Isuzu",
                "asset_account": "211",
                "accum_account": "214",
                "expense_account": "642",
                "original_cost": "120000000",
                "opening_accumulated_depreciation": "40000000",
                "useful_life_months": 24,
                "start_date": "2026-01-01"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(created_res.status(), StatusCode::CREATED);
    let asset: Value = test::read_body_json(created_res).await;
    let asset_id = asset["id"].as_i64().unwrap();
    assert_eq!(
        asset["accumulated_depreciation"].as_str(),
        Some("40000000.0000")
    );
    assert_eq!(asset["remaining_nbv"].as_str(), Some("80000000.0000"));

    // 4. PATCH validation -> 422 empty, 404 unknown, 200 valid + audit_logs
    let empty_patch = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri(&format!("/api/v1/assets/fixed-assets/{asset_id}"))
            .cookie(cookie.clone())
            .set_json(json!({}))
            .to_request(),
    )
    .await;
    assert_eq!(empty_patch.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let missing_patch = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri("/api/v1/assets/fixed-assets/999999")
            .cookie(cookie.clone())
            .set_json(json!({ "name": "Nope" }))
            .to_request(),
    )
    .await;
    assert_eq!(missing_patch.status(), StatusCode::NOT_FOUND);

    let patch_res = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri(&format!("/api/v1/assets/fixed-assets/{asset_id}"))
            .cookie(cookie.clone())
            .set_json(json!({ "name": "Xe tai Isuzu 2.5T", "expense_account": "641" }))
            .to_request(),
    )
    .await;
    assert_eq!(patch_res.status(), StatusCode::OK);
    let patched: Value = test::read_body_json(patch_res).await;
    assert_eq!(patched["name"].as_str(), Some("Xe tai Isuzu 2.5T"));
    assert_eq!(patched["expense_account"].as_str(), Some("641"));

    let audit_cnt: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_logs WHERE company_id = $1 AND action = 'UPDATE_FIXED_ASSET' AND entity_id = $2",
    )
    .bind(mst)
    .bind(asset_id.to_string())
    .fetch_one(&client_pool)
    .await
    .unwrap();
    assert_eq!(audit_cnt, 1);

    // 5. Run monthly depreciation -> populates asset_depreciation_lines & GET schedule + detail
    let dep_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/assets/depreciate-period")
            .cookie(cookie.clone())
            .set_json(json!({ "period_code": "2026-12", "idempotency_key": "fa-hub-dep-2026-12" }))
            .to_request(),
    )
    .await;
    assert_eq!(dep_res.status(), StatusCode::CREATED);

    let sched_res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/assets/depreciation-schedule?period_code=2026-12")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(sched_res.status(), StatusCode::OK);
    let sched: Vec<Value> = test::read_body_json(sched_res).await;
    assert_eq!(sched.len(), 1);
    assert_eq!(
        sched[0]["opening_accumulated"].as_str(),
        Some("40000000.0000")
    );
    assert_eq!(
        sched[0]["depreciation_amount"].as_str(),
        Some("5000000.0000")
    );
    assert_eq!(
        sched[0]["closing_accumulated"].as_str(),
        Some("45000000.0000")
    );
    assert_eq!(sched[0]["remaining_nbv"].as_str(), Some("75000000.0000"));
    assert_eq!(sched[0]["expense_account"].as_str(), Some("641"));

    let detail_res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!("/api/v1/assets/fixed-assets/{asset_id}"))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(detail_res.status(), StatusCode::OK);
    let detail: Value = test::read_body_json(detail_res).await;
    assert_eq!(detail["depreciation_history"].as_array().unwrap().len(), 1);
    assert!(detail["disposal"].is_null());

    // 6. Dispose asset -> PATCH after disposal must fail with 422 ASSET_ALREADY_DISPOSED
    let dispose_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/assets/{asset_id}/dispose"))
            .cookie(cookie.clone())
            .set_json(json!({
                "disposal_date": "2026-12-31",
                "reason": "Thanh ly cuoi nam",
                "proceeds_amount": "0",
                "vat_rate": "0",
                "idempotency_key": "fa-hub-dispose-1"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(dispose_res.status(), StatusCode::CREATED);

    let patch_after_dispose = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri(&format!("/api/v1/assets/fixed-assets/{asset_id}"))
            .cookie(cookie.clone())
            .set_json(json!({ "name": "Blocked" }))
            .to_request(),
    )
    .await;
    assert_eq!(
        patch_after_dispose.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
}
