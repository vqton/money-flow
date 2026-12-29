//! Live PostgreSQL HTTP contract tests for `/api/v1/payroll/adjustments` and `/api/v1/ops/audit-logs`.
//! Run with: `cargo test --test payroll_adjustments_and_audit_integration -- --ignored`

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
use sqlx::{Executor, postgres::PgPoolOptions};

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn payroll_adjustments_and_audit_logs_http_contract() {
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
    let _ = admin_pool
        .execute("DROP DATABASE IF EXISTS accounting_client_0108887777 WITH (FORCE)")
        .await;
    admin_pool.close().await;

    let control_pool = connect_control_pool(&cfg).await.expect("control pool");
    run_control_migrations(&control_pool)
        .await
        .expect("control migrations");

    let hash = hash_password("TestPass@2026").expect("hash");
    sqlx::query(
        "INSERT INTO provider_users (username, password_hash, full_name, role, is_active)
         VALUES ('pay_adj_admin', $1, 'Payroll Adj Admin', 'ADMIN', TRUE)
         ON CONFLICT (username) DO UPDATE SET password_hash = EXCLUDED.password_hash, role = 'ADMIN', is_active = TRUE",
    )
    .bind(&hash)
    .execute(&control_pool)
    .await
    .expect("seed user");

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(control_pool.clone()))
            .app_data(web::Data::new(cfg.clone()))
            .configure(configure_routes),
    )
    .await;

    // 1. Unauthenticated GET/POST must return 401
    for (method, uri) in [
        ("GET", "/api/v1/payroll/adjustments"),
        ("POST", "/api/v1/payroll/adjustments"),
        ("GET", "/api/v1/ops/audit-logs"),
    ] {
        let req = match method {
            "GET" => test::TestRequest::get().uri(uri).to_request(),
            _ => test::TestRequest::post()
                .uri(uri)
                .set_json(json!({}))
                .to_request(),
        };
        assert_eq!(
            test::call_service(&app, req).await.status(),
            StatusCode::UNAUTHORIZED
        );
    }

    // 2. Login, provision, activate & switch
    let login = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": "pay_adj_admin", "password": "TestPass@2026" }))
            .to_request(),
    )
    .await;
    assert_eq!(login.status(), StatusCode::OK);
    let cookie = login
        .response()
        .cookies()
        .next()
        .expect("cookie")
        .into_owned();

    let mst = "0108887777";
    let _ = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/firm/clients")
            .cookie(cookie.clone())
            .set_json(json!({ "company_id": mst, "legal_name": "DEMO Pay Adj Co" }))
            .to_request(),
    )
    .await;
    assert!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri(&format!("/api/v1/firm/clients/{mst}/provision"))
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status()
        .is_success()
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

    // Seed COA, periods, employee, run 2026-11 payroll
    assert!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/accounts/seed")
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status()
        .is_success()
    );
    for (p, s, e) in [
        ("2026-11", "2026-11-01", "2026-11-30"),
        ("2026-12", "2026-12-01", "2026-12-31"),
    ] {
        assert_eq!(
            test::call_service(
                &app,
                test::TestRequest::post()
                    .uri("/api/v1/accounting/periods")
                    .cookie(cookie.clone())
                    .set_json(json!({ "period_code": p, "start_date": s, "end_date": e }))
                    .to_request(),
            )
            .await
            .status(),
            StatusCode::CREATED
        );
    }
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/mdm/employees")
                .cookie(cookie.clone())
                .set_json(json!({
                    "code": "NV-001",
                    "full_name": "Nguyen Van Test",
                    "base_salary": "30000000",
                    "insurance_salary": "20000000",
                    "dependents_count": 1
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
                .set_json(json!({ "period_code": "2026-11", "idempotency_key": "pay-nov-1" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // 3. Post payroll adjustment: 201 Created -> 200 Replay -> 409 Conflict
    let adj_payload = json!({
        "period_code": "2026-12",
        "reference_period_code": "2026-11",
        "delta_gross": "0",
        "delta_employer_ins": "0",
        "delta_employee_ins": "0",
        "delta_pit": "-60000",
        "delta_net": "60000",
        "expense_account_code": "642",
        "insurance_account_code": "3383",
        "reason": "Dieu chinh thue TNCN",
        "idempotency_key": "adj-dec-1"
    });
    let r1 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/payroll/adjustments")
            .cookie(cookie.clone())
            .set_json(&adj_payload)
            .to_request(),
    )
    .await;
    assert_eq!(r1.status(), StatusCode::CREATED);

    let r2 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/payroll/adjustments")
            .cookie(cookie.clone())
            .set_json(&adj_payload)
            .to_request(),
    )
    .await;
    assert_eq!(r2.status(), StatusCode::OK);
    let b2: Value = test::read_body_json(r2).await;
    assert_eq!(b2["replayed"], true);

    let mismatch_payload = json!({
        "period_code": "2026-12",
        "reference_period_code": "2026-11",
        "delta_gross": "0",
        "delta_employer_ins": "0",
        "delta_employee_ins": "0",
        "delta_pit": "-60000",
        "delta_net": "60000",
        "expense_account_code": "641",
        "insurance_account_code": "3383",
        "reason": "Dieu chinh thue TNCN",
        "idempotency_key": "adj-dec-1"
    });
    let r_conflict = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/payroll/adjustments")
            .cookie(cookie.clone())
            .set_json(&mismatch_payload)
            .to_request(),
    )
    .await;
    assert_eq!(r_conflict.status(), StatusCode::CONFLICT);

    // 4. Verify GET /api/v1/payroll/adjustments and GET /api/v1/ops/audit-logs
    let list_adj = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/payroll/adjustments")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(list_adj.status(), StatusCode::OK);
    let adj_rows: Vec<Value> = test::read_body_json(list_adj).await;
    assert_eq!(adj_rows.len(), 1);

    let audit_res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/ops/audit-logs?search=CREATE_VOUCHER")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(audit_res.status(), StatusCode::OK);
    let audit_rows: Vec<Value> = test::read_body_json(audit_res).await;
    assert!(!audit_rows.is_empty());

    // 5. Close 2026-12 and verify new adjustment in closed period returns 422
    let _ = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/periods/2026-12/closing-entries")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/accounting/periods/2026-12/close")
                .cookie(cookie.clone())
                .to_request(),
        )
        .await
        .status(),
        StatusCode::OK
    );

    let closed_adj = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/payroll/adjustments")
            .cookie(cookie)
            .set_json(json!({
                "period_code": "2026-12",
                "reference_period_code": "2026-11",
                "delta_gross": "0",
                "delta_employer_ins": "0",
                "delta_employee_ins": "0",
                "delta_pit": "-10000",
                "delta_net": "10000",
                "expense_account_code": "642",
                "insurance_account_code": "3383",
                "reason": "Closed period test",
                "idempotency_key": "adj-dec-closed"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(closed_adj.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
