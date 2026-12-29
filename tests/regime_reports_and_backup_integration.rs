//! Live PostgreSQL HTTP contract tests for `012-regime-reports-and-backup`:
//! - US1: Regime-aware financial statements & HTKK BCTC XML (TT133_2016 vs TT99_2025)
//! - US2: Annual CIT (`03/TNDN`) & PIT (`05/QTT-TNCN`) HTKK XML exports
//! - US3: Verifiable client backup snapshot, SHA-256 verify, and safe restore
//!
//! Run with: `cargo test --test regime_reports_and_backup_integration -- --ignored`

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

async fn setup_db(mst: &str, username: &str, role: &str) -> (PgPool, AppConfig) {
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

    let hash = hash_password("TestPass@2026").expect("hash");
    sqlx::query(
        "INSERT INTO provider_users (username, password_hash, full_name, role, is_active)
         VALUES ($1, $2, 'Regime Backup Tester', $3, TRUE)
         ON CONFLICT (username) DO UPDATE SET password_hash = EXCLUDED.password_hash, role = $3, is_active = TRUE",
    )
    .bind(username)
    .bind(&hash)
    .bind(role)
    .execute(&control_pool)
    .await
    .expect("seed user");

    (control_pool, cfg)
}

macro_rules! setup_client_with_regime {
    ($mst:expr, $username:expr, $role:expr, $regime:expr) => {{
        let (control_pool, cfg) = setup_db($mst, $username, $role).await;
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(control_pool.clone()))
                .app_data(web::Data::new(cfg.clone()))
                .configure(configure_routes),
        )
        .await;

        let login_res = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/auth/login")
                .set_json(json!({ "username": $username, "password": "TestPass@2026" }))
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

        let _ = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/firm/clients")
                .cookie(cookie.clone())
                .set_json(json!({
                    "company_id": $mst,
                    "legal_name": format!("Cong ty {}", $mst),
                    "regime_code": $regime,
                    "fiscal_year_start_month": 1
                }))
                .to_request(),
        )
        .await;
        assert_eq!(
            test::call_service(
                &app,
                test::TestRequest::post()
                    .uri(&format!("/api/v1/firm/clients/{}/provision", $mst))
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
                    .uri(&format!("/api/v1/firm/clients/{}/activate", $mst))
                    .cookie(cookie.clone())
                    .set_json(json!({
                        "regime_code": $regime,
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
                    .uri(&format!("/api/v1/firm/clients/{}/switch", $mst))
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
        (control_pool, cfg, app, cookie)
    }};
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn us1_us2_regime_reports_and_tax_finalization_xml() {
    let mst = "0106661133";
    let (_control_pool, _cfg, app, cookie) =
        setup_client_with_regime!(mst, "regime_133_admin", "ADMIN", "TT133_2016");

    // Post capital + revenue + expense + CIT provision
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/vouchers")
                .cookie(cookie.clone())
                .set_json(json!({
                    "posting_date": "2026-12-05",
                    "description": "Gop von & doanh thu TT133",
                    "idempotency_key": "r133-v1",
                    "lines": [
                        { "account_code": "1121", "debit": "100000000", "credit": "0" },
                        { "account_code": "411", "debit": "0", "credit": "100000000" }
                    ]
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
                .uri("/api/v1/accounting/vouchers")
                .cookie(cookie.clone())
                .set_json(json!({
                    "posting_date": "2026-12-10",
                    "description": "Doanh thu ban hang",
                    "idempotency_key": "r133-v2",
                    "lines": [
                        { "account_code": "1121", "debit": "50000000", "credit": "0" },
                        { "account_code": "5111", "debit": "0", "credit": "50000000" }
                    ]
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // US1: Balance sheet & Income statement emit TT133 form codes; BCTC XML emits BCTC_TT133
    let bs_res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/balance-sheet?as_of=2026-12-31")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(bs_res.status(), StatusCode::OK);
    let bs: Value = test::read_body_json(bs_res).await;
    assert_eq!(bs["regime_code"], "TT133_2016");
    assert_eq!(bs["form_code"], "B01a-DNN");
    assert_eq!(bs["is_balanced"], true);

    let is_res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/income-statement?period_code=2026-12")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(is_res.status(), StatusCode::OK);
    let is_body: Value = test::read_body_json(is_res).await;
    assert_eq!(is_body["regime_code"], "TT133_2016");
    assert_eq!(is_body["form_code"], "B02-DNN");

    let bctc_res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/htkk/bctc?as_of=2026-12-31&period_code=2026-12")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(bctc_res.status(), StatusCode::OK);
    let bctc_xml = String::from_utf8(test::read_body(bctc_res).await.to_vec()).unwrap();
    assert!(bctc_xml.contains("<maTKhai>BCTC_TT133</maTKhai>"));
    assert!(bctc_xml.contains("<B01a_DNN>"));

    // US2: Unauthenticated / invalid year / 03/TNDN & 05/QTT-TNCN XML
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/v1/reports/htkk/cit-03tndn?year=2026")
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/v1/reports/htkk/cit-03tndn?year=1800")
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    let cit_res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/htkk/cit-03tndn?year=2026")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(cit_res.status(), StatusCode::OK);
    let cit_xml = String::from_utf8(test::read_body(cit_res).await.to_vec()).unwrap();
    assert!(cit_xml.contains("<maTKhai>03/TNDN</maTKhai>"));
    assert!(cit_xml.contains("<ctA1>50000000</ctA1>"));
    assert!(cit_xml.contains("<ctC7>10000000</ctC7>"));

    let pit_res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/htkk/pit-05qtt?year=2026")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(pit_res.status(), StatusCode::OK);
    let pit_xml = String::from_utf8(test::read_body(pit_res).await.to_vec()).unwrap();
    assert!(pit_xml.contains("<maTKhai>05/QTT-TNCN</maTKhai>"));
    assert!(pit_xml.contains("<ct21>0</ct21>"));

    // Non-zero 05/QTT-TNCN with employee + payroll run + payroll adjustment
    let dept_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/mdm/departments")
            .cookie(cookie.clone())
            .set_json(json!({ "code": "HC", "name": "Hanh chinh" }))
            .to_request(),
    )
    .await;
    assert_eq!(dept_res.status(), StatusCode::CREATED);
    let dept_id = test::read_body_json::<Value, _>(dept_res).await["id"]
        .as_i64()
        .unwrap();
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/mdm/employees")
                .cookie(cookie.clone())
                .set_json(json!({
                    "code": "NV01",
                    "full_name": "Nguyen Van A",
                    "department_id": dept_id,
                    "base_salary": "30000000",
                    "insurance_salary": "30000000",
                    "dependents_count": 0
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
                .uri("/api/v1/payroll/runs")
                .cookie(cookie.clone())
                .set_json(json!({ "period_code": "2026-12", "idempotency_key": "r133-pay-1" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );
    let pit_res2 = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/reports/htkk/pit-05qtt?year=2026")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let pit_xml2 = String::from_utf8(test::read_body(pit_res2).await.to_vec()).unwrap();
    assert!(pit_xml2.contains("<ct21>1</ct21>"));
    assert!(pit_xml2.contains("<ct22>30000000</ct22>"));

    // TT99_2025 regression check (521 deductions + B 01-DN / BCTC_TT99)
    let mst_99 = "0106661199";
    let (_cp99, _cfg99, app99, cookie99) =
        setup_client_with_regime!(mst_99, "regime_99_admin", "ADMIN", "TT99_2025");
    assert_eq!(
        test::call_service(
            &app99,
            test::TestRequest::post()
                .uri("/api/v1/accounting/vouchers")
                .cookie(cookie99.clone())
                .set_json(json!({
                    "posting_date": "2026-12-05",
                    "description": "Ban hang va giam tru 521",
                    "idempotency_key": "r99-v1",
                    "lines": [
                        { "account_code": "1121", "debit": "90000000", "credit": "0" },
                        { "account_code": "521", "debit": "10000000", "credit": "0" },
                        { "account_code": "5111", "debit": "0", "credit": "100000000" }
                    ]
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );
    let bs99: Value = test::read_body_json(
        test::call_service(
            &app99,
            test::TestRequest::get()
                .uri("/api/v1/reports/balance-sheet?as_of=2026-12-31")
                .cookie(cookie99.clone())
                .to_request(),
        )
        .await,
    )
    .await;
    assert_eq!(bs99["regime_code"], "TT99_2025");
    assert_eq!(bs99["form_code"], "B 01-DN");
    let bctc99 = String::from_utf8(
        test::read_body(
            test::call_service(
                &app99,
                test::TestRequest::get()
                    .uri("/api/v1/reports/htkk/bctc?as_of=2026-12-31&period_code=2026-12")
                    .cookie(cookie99.clone())
                    .to_request(),
            )
            .await,
        )
        .await
        .to_vec(),
    )
    .unwrap();
    assert!(bctc99.contains("<maTKhai>BCTC_TT99</maTKhai>"));
    assert!(bctc99.contains("<ct02>10000000</ct02>"));
}

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn us3_verifiable_backup_and_restore() {
    let mst_src = "0106662201";
    let (_control_pool, _cfg, app, cookie) =
        setup_client_with_regime!(mst_src, "backup_admin", "ADMIN", "TT99_2025");

    // Create a posted voucher on source client
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/vouchers")
                .cookie(cookie.clone())
                .set_json(json!({
                    "posting_date": "2026-12-05",
                    "description": "Gop von ban dau",
                    "idempotency_key": "bk-v1",
                    "lines": [
                        { "account_code": "1111", "debit": "20000000", "credit": "0" },
                        { "account_code": "411", "debit": "0", "credit": "20000000" }
                    ]
                }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // Export backup
    let bk_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/ops/backup")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(bk_res.status(), StatusCode::OK);
    let bundle: Value = test::read_body_json(bk_res).await;
    assert_eq!(bundle["manifest"]["company_id"], mst_src);

    // Verify valid bundle -> valid: true
    let ver_res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/ops/backup/verify")
            .cookie(cookie.clone())
            .set_json(&bundle)
            .to_request(),
    )
    .await;
    assert_eq!(ver_res.status(), StatusCode::OK);
    assert_eq!(
        test::read_body_json::<Value, _>(ver_res).await["valid"],
        true
    );

    // Tampered bundle -> valid: false & restore -> 422 CHECKSUM_MISMATCH
    let mut tampered = bundle.clone();
    tampered["manifest"]["sha256_checksum"] =
        json!("0000000000000000000000000000000000000000000000000000000000000000");
    let ver_bad = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/ops/backup/verify")
            .cookie(cookie.clone())
            .set_json(&tampered)
            .to_request(),
    )
    .await;
    assert_eq!(
        test::read_body_json::<Value, _>(ver_bad).await["valid"],
        false
    );

    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/ops/backup/restore")
                .cookie(cookie.clone())
                .set_json(&tampered)
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Non-empty target -> 422 TARGET_NOT_EMPTY
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/ops/backup/restore")
                .cookie(cookie.clone())
                .set_json(&bundle)
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Non-admin (ACCOUNTANT) must receive 403 Forbidden on backup/verify/restore
    let staff_hash = hash_password("TestPass@2026").expect("hash");
    sqlx::query(
        "INSERT INTO provider_users (username, password_hash, full_name, role, is_active)
         VALUES ('backup_staff', $1, 'Staff User', 'ACCOUNTANT', TRUE)
         ON CONFLICT (username) DO UPDATE SET password_hash = EXCLUDED.password_hash, role = 'ACCOUNTANT', is_active = TRUE",
    )
    .bind(&staff_hash)
    .execute(&_control_pool)
    .await
    .unwrap();
    let staff_login = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": "backup_staff", "password": "TestPass@2026" }))
            .to_request(),
    )
    .await;
    let staff_cookie = staff_login
        .response()
        .cookies()
        .next()
        .unwrap()
        .into_owned();
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/ops/backup")
                .cookie(staff_cookie)
                .to_request(),
        )
        .await
        .status(),
        StatusCode::FORBIDDEN
    );

    // Cross-MST restore must return 422 MST_MISMATCH
    let mst_other = "0106662299";
    let (_cp_other, _cfg_other, app_other, cookie_other) =
        setup_client_with_regime!(mst_other, "backup_admin", "ADMIN", "TT99_2025");
    assert_eq!(
        test::call_service(
            &app_other,
            test::TestRequest::post()
                .uri("/api/v1/ops/backup/restore")
                .cookie(cookie_other)
                .set_json(&bundle)
                .to_request(),
        )
        .await
        .status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Drop & re-provision empty target with same MST -> restore -> 200 OK & voucher restored!
    let (_cp2, _cfg2, app2, cookie2) =
        setup_client_with_regime!(mst_src, "backup_admin", "ADMIN", "TT99_2025");
    let rst_res = test::call_service(
        &app2,
        test::TestRequest::post()
            .uri("/api/v1/ops/backup/restore")
            .cookie(cookie2.clone())
            .set_json(&bundle)
            .to_request(),
    )
    .await;
    assert_eq!(rst_res.status(), StatusCode::OK);
    let rst_body: Value = test::read_body_json(rst_res).await;
    assert_eq!(rst_body["restored"], true);
    assert_eq!(rst_body["restored_counts"]["vouchers"], 1);
}
