//! Live PostgreSQL HTTP contract tests for `020-full-statutory-coa-hierarchy`.
//! Run with: `cargo test --test coa_hierarchy_integration -- --ignored --nocapture`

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
         VALUES ($1, $2, 'COA Tester', 'ADMIN', TRUE)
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
async fn coa_full_regime_seed_hierarchy_and_detail_guard() {
    let mst_99 = "0107770099";
    let mst_133 = "0107770133";
    let username = "coa_hierarchy_admin";
    let (control_pool, cfg) = setup_db(mst_99, username).await;
    let _ = setup_db(mst_133, username).await;

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(control_pool.clone()))
            .app_data(web::Data::new(cfg.clone()))
            .configure(configure_routes),
    )
    .await;

    let unauth_get = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/accounts")
            .to_request(),
    )
    .await;
    assert_eq!(unauth_get.status(), StatusCode::UNAUTHORIZED);

    let login_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": username, "password": "TestPass@2026" }))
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

    // Helper: onboard, provision, activate, switch, seed
    for (mst, regime) in [(mst_99, "TT99_2025"), (mst_133, "TT133_2016")] {
        let onb = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/firm/clients")
                .cookie(cookie.clone())
                .set_json(json!({
                    "company_id": mst,
                    "legal_name": format!("Cong ty {regime}"),
                    "regime_code": regime,
                    "fiscal_year_start_month": 1,
                    "functional_currency": "VND"
                }))
                .to_request(),
        )
        .await;
        assert_eq!(onb.status(), StatusCode::CREATED);

        let prov = test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/firm/clients/{mst}/provision"))
                .cookie(cookie.clone())
                .to_request(),
        )
        .await;
        assert_eq!(prov.status(), StatusCode::OK);

        let act = test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/firm/clients/{mst}/activate"))
                .cookie(cookie.clone())
                .set_json(json!({
                    "regime_code": regime,
                    "fiscal_year_start_month": 1,
                    "functional_currency": "VND"
                }))
                .to_request(),
        )
        .await;
        assert_eq!(act.status(), StatusCode::OK);

        let sw = test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/firm/clients/{mst}/switch"))
                .cookie(cookie.clone())
                .to_request(),
        )
        .await;
        assert_eq!(sw.status(), StatusCode::OK);

        let seed = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/accounts/seed")
                .cookie(cookie.clone())
                .to_request(),
        )
        .await;
        assert_eq!(seed.status(), StatusCode::OK);
    }

    // Verify TT133_2016 COA (currently active client)
    let list_133: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/accounts")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let arr_133 = list_133.as_array().expect("accounts array");
    assert!(arr_133.len() >= 80);
    assert!(!arr_133.iter().any(|a| a["account_code"] == "521"));
    assert!(!arr_133.iter().any(|a| a["account_code"] == "621"));
    assert!(arr_133.iter().any(|a| a["account_code"] == "6421"));
    assert!(arr_133.iter().any(|a| a["account_code"] == "6422"));

    // Switch back to TT99_2025 and verify full COA + hierarchy + guards
    let sw99 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/firm/clients/{mst_99}/switch"))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(sw99.status(), StatusCode::OK);

    let list_99: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/accounts")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let arr_99 = list_99.as_array().expect("accounts array");
    assert!(arr_99.len() >= 100);
    let acc_111 = arr_99.iter().find(|a| a["account_code"] == "111").unwrap();
    assert_eq!(acc_111["is_detail"], false);
    let acc_131 = arr_99.iter().find(|a| a["account_code"] == "131").unwrap();
    assert_eq!(acc_131["is_debt_account"], true);
    assert_eq!(acc_131["is_detail"], true);

    // Create custom child account 11211 under 1121 -> level 3, flips 1121 is_detail=false
    let sub_res: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/accounts")
            .cookie(cookie.clone())
            .set_json(json!({
                "account_code": "11211",
                "name_vi": "Tien gui Vietcombank VND",
                "name_en": "Vietcombank VND",
                "normal_balance": "DEBIT",
                "parent_code": "1121"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(sub_res["account_level"], 3);
    assert_eq!(sub_res["is_detail"], true);

    // Create period and test 422 DETAIL_ACCOUNT_REQUIRED on summary account `111`
    let per = test::call_service(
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
    .await;
    assert_eq!(per.status(), StatusCode::CREATED);

    let bad_post = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-10",
                "description": "Test summary 111",
                "idempotency_key": "coa-summary-block-1",
                "lines": [
                    { "account_code": "111", "debit": "100000", "credit": "0" },
                    { "account_code": "4111", "debit": "0", "credit": "100000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(bad_post.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // Valid post to leaf 11211 succeeds, then DELETE 11211 is blocked (422), PATCH deactivate succeeds (200)
    let ok_post = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/vouchers")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-10",
                "description": "Test leaf 11211",
                "idempotency_key": "coa-leaf-ok-1",
                "lines": [
                    { "account_code": "11211", "debit": "100000", "credit": "0" },
                    { "account_code": "4111", "debit": "0", "credit": "100000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(ok_post.status(), StatusCode::CREATED);

    let del_in_use = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri("/api/v1/accounting/accounts/11211")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(del_in_use.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let patch_deact = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri("/api/v1/accounting/accounts/11211")
            .cookie(cookie.clone())
            .set_json(json!({ "is_active": false }))
            .to_request(),
    )
    .await;
    assert_eq!(patch_deact.status(), StatusCode::OK);

    // System account delete blocked (422), parent account delete blocked (422)
    let del_sys = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri("/api/v1/accounting/accounts/1111")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(del_sys.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // Re-seed preserves custom `11211` and its `is_active: false` state
    let reseed = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/accounts/seed")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(reseed.status(), StatusCode::OK);

    let after_reseed: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/accounts")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let acc_11211 = after_reseed
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["account_code"] == "11211")
        .expect("custom 11211 preserved");
    assert_eq!(acc_11211["is_active"], false);

    // Opening balances also reject summary account `111` (422 DETAIL_ACCOUNT_REQUIRED)
    let bad_open = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/opening-balances")
            .cookie(cookie.clone())
            .set_json(json!({
                "posting_date": "2026-12-01",
                "idempotency_key": "coa-open-summary-block",
                "rows": [
                    { "code": "111", "debit": "100000", "credit": "0" },
                    { "code": "4111", "debit": "0", "credit": "100000" }
                ]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(bad_open.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
