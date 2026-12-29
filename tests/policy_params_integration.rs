//! Live PostgreSQL integration test for Statutory Policy Parameters (`008-statutory-policy-params`).

use accounting::{
    config::AppConfig,
    configure_routes,
    firm::{
        auth::{ProviderRole, hash_password},
        db::{connect_control_pool, run_control_migrations},
    },
    payroll::load_payroll_policy_for_date,
};
use actix_web::{App, http::StatusCode, test, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn policy_params_rbac_overlap_and_payroll_resolution() {
    let cfg = AppConfig::from_env();
    let pool = connect_control_pool(&cfg).await.expect("control pool");
    run_control_migrations(&pool).await.expect("migrations");

    let pw = hash_password("TestPass@2026").expect("hash");
    for (u, r) in [
        ("policy_admin_test", ProviderRole::Admin),
        ("policy_acct_test", ProviderRole::Accountant),
    ] {
        sqlx::query(
            "INSERT INTO provider_users (username, password_hash, full_name, role, is_active)
             VALUES ($1, $2, $1, $3, TRUE)
             ON CONFLICT (username) DO UPDATE SET password_hash = EXCLUDED.password_hash, role = EXCLUDED.role",
        )
        .bind(u)
        .bind(&pw)
        .bind(r.as_str())
        .execute(&pool)
        .await
        .expect("upsert user");
    }

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(cfg.clone()))
            .configure(configure_routes),
    )
    .await;

    // 1. Unauthenticated -> 401
    let unauth = test::TestRequest::get()
        .uri("/api/v1/firm/policy-params")
        .to_request();
    assert_eq!(
        test::call_service(&app, unauth).await.status(),
        StatusCode::UNAUTHORIZED
    );

    // Login as ACCOUNTANT -> POST returns 403
    let acct_login = test::TestRequest::post()
        .uri("/api/v1/auth/login")
        .set_json(
            serde_json::json!({ "username": "policy_acct_test", "password": "TestPass@2026" }),
        )
        .to_request();
    let acct_res = test::call_service(&app, acct_login).await;
    let acct_cookie = acct_res
        .response()
        .cookies()
        .next()
        .expect("cookie")
        .into_owned();

    let acct_post = test::TestRequest::post()
        .uri("/api/v1/firm/policy-params")
        .cookie(acct_cookie)
        .set_json(serde_json::json!({
            "param_key": "TEST_PARAM_KEY",
            "param_value": "100",
            "effective_from": "2026-01-01",
            "legal_basis": "Test",
            "description": "Test"
        }))
        .to_request();
    assert_eq!(
        test::call_service(&app, acct_post).await.status(),
        StatusCode::FORBIDDEN
    );

    // Login as ADMIN -> 201 create + 422 overlap
    let adm_login = test::TestRequest::post()
        .uri("/api/v1/auth/login")
        .set_json(
            serde_json::json!({ "username": "policy_admin_test", "password": "TestPass@2026" }),
        )
        .to_request();
    let adm_res = test::call_service(&app, adm_login).await;
    let adm_cookie = adm_res
        .response()
        .cookies()
        .next()
        .expect("cookie")
        .into_owned();

    sqlx::query("DELETE FROM statutory_policy_params WHERE param_key = 'TEST_POLICY_2027'")
        .execute(&pool)
        .await
        .expect("cleanup");

    let create_req = test::TestRequest::post()
        .uri("/api/v1/firm/policy-params")
        .cookie(adm_cookie.clone())
        .set_json(serde_json::json!({
            "param_key": "TEST_POLICY_2027",
            "param_value": "20000000",
            "effective_from": "2027-01-01",
            "legal_basis": "NQ Test",
            "description": "Test 2027"
        }))
        .to_request();
    assert_eq!(
        test::call_service(&app, create_req).await.status(),
        StatusCode::CREATED
    );

    let overlap_req = test::TestRequest::post()
        .uri("/api/v1/firm/policy-params")
        .cookie(adm_cookie)
        .set_json(serde_json::json!({
            "param_key": "TEST_POLICY_2027",
            "param_value": "21000000",
            "effective_from": "2027-06-01",
            "legal_basis": "NQ Overlap",
            "description": "Overlap"
        }))
        .to_request();
    assert_eq!(
        test::call_service(&app, overlap_req).await.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Date-aware & region-aware payroll policy resolution
    let p25 = load_payroll_policy_for_date(&pool, NaiveDate::from_ymd_opt(2025, 12, 31).unwrap())
        .await
        .expect("2025");
    let p26_h1 = load_payroll_policy_for_date(&pool, NaiveDate::from_ymd_opt(2026, 6, 30).unwrap())
        .await
        .expect("2026-06-30");
    let p26_h2 = load_payroll_policy_for_date(&pool, NaiveDate::from_ymd_opt(2026, 7, 1).unwrap())
        .await
        .expect("2026-07-01");
    let p26 = load_payroll_policy_for_date(&pool, NaiveDate::from_ymd_opt(2026, 12, 31).unwrap())
        .await
        .expect("2026");
    let p26_r4 = accounting::payroll::load_payroll_policy_for_date_and_region(
        &pool,
        NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
        4,
    )
    .await
    .expect("2026 region 4");
    let p27_r1 = accounting::payroll::load_payroll_policy_for_date_and_region(
        &pool,
        NaiveDate::from_ymd_opt(2027, 1, 15).unwrap(),
        1,
    )
    .await
    .expect("2027 region 1");
    assert_eq!(p25.personal_deduction, Decimal::new(11_000_000, 0));
    assert_eq!(p25.unemployment_cap, Decimal::new(99_200_000, 0));
    assert_eq!(p26_h1.insurance_cap, Decimal::new(46_800_000, 0));
    assert_eq!(p26_h2.insurance_cap, Decimal::new(50_600_000, 0));
    assert_eq!(p26.personal_deduction, Decimal::new(15_500_000, 0));
    assert_eq!(p26.dependent_deduction, Decimal::new(6_200_000, 0));
    assert_eq!(p26.insurance_cap, Decimal::new(50_600_000, 0));
    assert_eq!(p26.unemployment_cap, Decimal::new(106_200_000, 0));
    assert_eq!(p26_r4.unemployment_cap, Decimal::new(74_000_000, 0));
    assert_eq!(p27_r1.unemployment_cap, Decimal::new(114_000_000, 0));

    // Date-aware VAT_REDUCED_RATE (8% valid through 2026-12-31, rejected from 2027-01-01)
    accounting::firm::policy_params::validate_vat_rate_for_date(
        &pool,
        Decimal::new(8, 0),
        NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
    )
    .await
    .expect("8% valid on 2026-12-31");
    assert!(
        accounting::firm::policy_params::validate_vat_rate_for_date(
            &pool,
            Decimal::new(8, 0),
            NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
        )
        .await
        .is_err()
    );
    accounting::firm::policy_params::validate_vat_rate_for_date(
        &pool,
        Decimal::new(10, 0),
        NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
    )
    .await
    .expect("10% valid on 2027-01-01");
}
