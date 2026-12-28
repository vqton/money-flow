//! Live PostgreSQL integration tests for Chặn 2 (2A..2C):
//! Regime COA, Master Data, E-Invoice VAT Ledger, Direct Cash/Bank,
//! Fixed Assets & Prepaid Amortization, Payroll, CIT Provision, and FX Revaluation.
//! Run with: `cargo test --test subsystems_2a_2c_integration -- --ignored --nocapture`

use accounting::{
    config::AppConfig,
    configure_routes,
    firm::{
        auth::hash_password,
        db::{connect_control_pool, run_control_migrations},
    },
};
use actix_web::{App, http::StatusCode, test, web};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn chan_2_core_subsystems_end_to_end() {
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

    // 1. Unauthenticated 401 checks on new endpoints.
    for uri in [
        "/api/v1/accounting/uoms",
        "/api/v1/mdm/employees",
        "/api/v1/mdm/departments",
        "/api/v1/tax/vat-ledger?period_code=2026-01",
        "/api/v1/assets/fixed-assets",
        "/api/v1/assets/prepaid",
        "/api/v1/payroll/runs",
        "/api/v1/accounting/exchange-rates",
    ] {
        assert_eq!(
            test::call_service(&app, test::TestRequest::get().uri(uri).to_request())
                .await
                .status(),
            StatusCode::UNAUTHORIZED,
            "expected 401 for {uri}"
        );
    }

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
    .unwrap();

    let mst = "0300000201";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC CHAN 2 CO")
    .bind(&db_name)
    .execute(&control_pool)
    .await
    .unwrap();

    let admin_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect("postgres://dev:123456@127.0.0.1:5432/postgres")
        .await
        .unwrap();
    sqlx::query(&format!(
        r#"DROP DATABASE IF EXISTS "{db_name}" WITH (FORCE)"#
    ))
    .execute(&admin_pool)
    .await
    .unwrap();
    sqlx::query(&format!(r#"CREATE DATABASE "{db_name}" ENCODING 'UTF8'"#))
        .execute(&admin_pool)
        .await
        .unwrap();

    let client_url = format!("postgres://dev:123456@127.0.0.1:5432/{db_name}");
    let client_pool = PgPoolOptions::new()
        .max_connections(8)
        .connect(&client_url)
        .await
        .unwrap();
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .unwrap();

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, $2, 'TT99_2025', 1, 'VND')",
    )
    .bind(mst)
    .bind("SYNTHETIC CHAN 2 CO")
    .execute(&client_pool)
    .await
    .unwrap();

    for (pcode, sdate, edate, closed) in [
        ("2026-01", "2026-01-01", "2026-01-31", false),
        ("2026-02", "2026-02-01", "2026-02-28", true),
    ] {
        sqlx::query(
            "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
             VALUES ($1, $2, $3::date, $4::date, $5)",
        )
        .bind(mst)
        .bind(pcode)
        .bind(sdate)
        .bind(edate)
        .bind(closed)
        .execute(&client_pool)
        .await
        .unwrap();
    }

    // Login & switch client
    let login_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({"username": "owner", "password": "admin123"}))
            .to_request(),
    )
    .await;
    assert_eq!(login_resp.status(), StatusCode::OK);
    let cookie = login_resp.response().cookies().next().unwrap().into_owned();

    let switch_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/firm/clients/{mst}/switch"))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(switch_resp.status(), StatusCode::OK);

    // 2A.1 Seed COA (TT99_2025 includes 413, 8211)
    let seed_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/accounts/seed")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .to_request(),
    )
    .await;
    assert_eq!(seed_resp.status(), StatusCode::OK);

    // 2A.2 Master data: UOM, Department, Employee
    let uom_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/uoms")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({"code": "CAI", "name": "Cái"}))
            .to_request(),
    )
    .await;
    assert_eq!(uom_resp.status(), StatusCode::CREATED);

    let dept_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/mdm/departments")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({"code": "QLDN", "name": "Quản lý doanh nghiệp", "default_expense_account": "642"}))
            .to_request(),
    )
    .await;
    assert_eq!(dept_resp.status(), StatusCode::CREATED);
    let dept_id = test::read_body_json::<Value, _>(dept_resp).await["id"]
        .as_i64()
        .unwrap();

    let emp_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/mdm/employees")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({
                "code": "NV01",
                "full_name": "Nguyễn Văn A",
                "department_id": dept_id,
                "base_salary": "20000000",
                "insurance_salary": "20000000",
                "dependents_count": 1
            }))
            .to_request(),
    )
    .await;
    assert_eq!(emp_resp.status(), StatusCode::CREATED);

    // 2A.3 Direct Cash/Bank + E-invoice metadata -> VAT ledger
    let cash_in_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/cash/transactions")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({
                "tx_type": "BANK_IN",
                "posting_date": "2026-01-10",
                "amount": "100000000",
                "counterpart_account": "5111",
                "vat_amount": "10000000",
                "description": "Thu tiền bán dịch vụ kèm HĐĐT",
                "idempotency_key": "cash-in-1",
                "invoice_serial": "1C26TAA",
                "invoice_no": "0000101",
                "invoice_date": "2026-01-10",
                "partner_tax_code": "0101234567"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(cash_in_resp.status(), StatusCode::CREATED);

    // Replay same idempotency_key -> 200 OK
    let cash_replay = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/cash/transactions")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({
                "tx_type": "BANK_IN",
                "posting_date": "2026-01-10",
                "amount": "100000000",
                "counterpart_account": "5111",
                "vat_amount": "10000000",
                "description": "Thu tiền bán dịch vụ kèm HĐĐT",
                "idempotency_key": "cash-in-1",
                "invoice_serial": "1C26TAA",
                "invoice_no": "0000101",
                "invoice_date": "2026-01-10",
                "partner_tax_code": "0101234567"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(cash_replay.status(), StatusCode::OK);

    let vat_ledger_resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/tax/vat-ledger?period_code=2026-01&direction=OUTPUT")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .to_request(),
    )
    .await;
    assert_eq!(vat_ledger_resp.status(), StatusCode::OK);
    let vat_rows: Vec<Value> = test::read_body_json(vat_ledger_resp).await;
    assert_eq!(vat_rows.len(), 1);
    assert_eq!(vat_rows[0]["invoice_no"], "0000101");

    // 2B.1 Fixed Asset + Depreciation
    let fa_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/assets/fixed-assets")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({
                "code": "TSCD-01",
                "name": "Máy chủ Dell",
                "original_cost": "12000000",
                "useful_life_months": 12,
                "start_date": "2026-01-01"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(fa_resp.status(), StatusCode::CREATED);

    let dep_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/assets/depreciate-period")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({"period_code": "2026-01", "idempotency_key": "dep-2026-01"}))
            .to_request(),
    )
    .await;
    assert_eq!(dep_resp.status(), StatusCode::CREATED);
    let dep_body: Value = test::read_body_json(dep_resp).await;
    assert_eq!(
        dep_body["total_amount"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(1_000_000, 0)
    );

    // Same key replay -> 200 OK; different key -> 409 Conflict
    let dep_replay = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/assets/depreciate-period")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({"period_code": "2026-01", "idempotency_key": "dep-2026-01"}))
            .to_request(),
    )
    .await;
    assert_eq!(dep_replay.status(), StatusCode::OK);

    let dep_conflict = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/assets/depreciate-period")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({"period_code": "2026-01", "idempotency_key": "dep-2026-01-diff"}))
            .to_request(),
    )
    .await;
    assert_eq!(dep_conflict.status(), StatusCode::CONFLICT);

    // Closed period 2026-02 -> 422
    let dep_closed = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/assets/depreciate-period")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({"period_code": "2026-02", "idempotency_key": "dep-2026-02"}))
            .to_request(),
    )
    .await;
    assert_eq!(dep_closed.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 2B.2 Prepaid Expense + Amortization
    let pp_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/assets/prepaid")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({
                "code": "CPTT-01",
                "name": "Bảo hiểm cháy nổ 12 tháng",
                "total_amount": "6000000",
                "useful_life_months": 12,
                "start_date": "2026-01-01"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(pp_resp.status(), StatusCode::CREATED);

    let amort_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/assets/amortize-period")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({"period_code": "2026-01", "idempotency_key": "amort-2026-01"}))
            .to_request(),
    )
    .await;
    assert_eq!(amort_resp.status(), StatusCode::CREATED);

    // 2C.1 Payroll Run
    let pay_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/payroll/runs")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({"period_code": "2026-01", "idempotency_key": "pay-2026-01"}))
            .to_request(),
    )
    .await;
    assert_eq!(pay_resp.status(), StatusCode::CREATED);

    // 2C.2 CIT Provision
    let cit_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/tax/cit-provision")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({
                "period_code": "2026-01",
                "non_deductible_expenses": "0",
                "loss_carryforward": "0",
                "idempotency_key": "cit-2026-01"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(cit_resp.status(), StatusCode::CREATED);
    let cit_body: Value = test::read_body_json(cit_resp).await;
    assert!(
        cit_body["cit_amount"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap()
            > Decimal::ZERO
    );

    // 2C.3 FX Rate + Revaluation (413)
    let rate_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/exchange-rates")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({
                "currency_code": "USD",
                "rate_date": "2026-01-31",
                "rate": "25500"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(rate_resp.status(), StatusCode::CREATED);

    let fx_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/accounting/periods/2026-01/fx-revaluation")
            .cookie(cookie.clone())
            .insert_header(("X-Client-Context", mst))
            .set_json(json!({
                "currency_code": "USD",
                "closing_rate": "25500",
                "monetary_items": [
                    {
                        "account_code": "1122",
                        "is_asset": true,
                        "foreign_amount": "1000",
                        "book_vnd_amount": "25000000"
                    }
                ],
                "idempotency_key": "fx-2026-01"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(fx_resp.status(), StatusCode::CREATED);
    let fx_body: Value = test::read_body_json(fx_resp).await;
    assert_eq!(
        fx_body["net_fx_diff"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        Decimal::new(500_000, 0)
    );
}
