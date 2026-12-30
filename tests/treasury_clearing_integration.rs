//! Live PostgreSQL integration tests for standalone AR/AP debt clearing (`Cấn trừ công nợ`).
//! Run with: `cargo test --test treasury_clearing_integration -- --ignored --nocapture`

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
async fn standalone_debt_clearing_ap_advance_and_idempotency_roundtrip() {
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

    // 1. Unauthenticated requests must return 401
    let unauth_get = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/treasury/ar-ap/unapplied-credits?partner_type=SUPPLIER")
            .to_request(),
    )
    .await;
    assert_eq!(unauth_get.status(), StatusCode::UNAUTHORIZED);

    let unauth_post = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar-ap/clear")
            .set_json(json!({
                "partner_type": "SUPPLIER",
                "partner_id": 1,
                "clearing_date": "2026-12-30",
                "idempotency_key": "unauth-1",
                "items": [{ "settlement_voucher_id": 1, "invoice_voucher_id": 2, "amount": "100" }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(unauth_post.status(), StatusCode::UNAUTHORIZED);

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

    let mst = "0300000332";
    let db_name = format!("accounting_client_{mst}");
    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE'",
    )
    .bind(mst)
    .bind("SYNTHETIC CLEARING TEST CO")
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
         VALUES ($1, 'SYNTHETIC CLEARING TEST CO', 'TT99_2025', 1, 'VND')",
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
                .set_json(json!({ "period_code": "2026-12", "start_date": "2026-12-01", "end_date": "2026-12-31" }))
                .to_request(),
        )
        .await
        .status(),
        StatusCode::CREATED
    );

    // 3. Create supplier + post 100M advance payment (no invoice yet) + post 200M service purchase credit bill
    let sup_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/suppliers")
            .cookie(cookie.clone())
            .set_json(
                json!({ "code": "NCC01", "name": "Cty Vat Tu Test", "tax_code": "0309998881" }),
            )
            .to_request(),
    )
    .await;
    assert_eq!(sup_resp.status(), StatusCode::CREATED);
    let sup_json: Value = test::read_body_json(sup_resp).await;
    let supplier_id = sup_json["id"].as_i64().unwrap();

    let adv_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ap/payments")
            .cookie(cookie.clone())
            .set_json(json!({
                "supplier_id": supplier_id,
                "posting_date": "2026-12-01",
                "amount": "100000000",
                "cash_account_code": "1111",
                "description": "Tam ung NCC01",
                "idempotency_key": "adv-ncc01-1"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(adv_resp.status(), StatusCode::CREATED);
    let adv_json: Value = test::read_body_json(adv_resp).await;
    let adv_voucher_id = adv_json["voucher"]["id"].as_i64().unwrap();

    let bill_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/service-purchases")
            .cookie(cookie.clone())
            .set_json(json!({
                "supplier_id": supplier_id,
                "posting_date": "2026-12-15",
                "payment_mode": "CREDIT",
                "description": "Mua dich vu test",
                "idempotency_key": "sp-ncc01-1",
                "lines": [{
                    "description": "Van chuyen",
                    "debit_account_code": "642",
                    "amount": "200000000",
                    "vat_rate": "0"
                }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(bill_resp.status(), StatusCode::CREATED);
    let bill_json: Value = test::read_body_json(bill_resp).await;
    let bill_voucher_id = bill_json["voucher"]["id"].as_i64().unwrap();

    // 4. Verify GET unapplied-credits returns the 100M advance
    let credits_resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!(
                "/api/v1/treasury/ar-ap/unapplied-credits?partner_type=SUPPLIER&partner_id={supplier_id}"
            ))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(credits_resp.status(), StatusCode::OK);
    let credits: Vec<Value> = test::read_body_json(credits_resp).await;
    assert_eq!(credits.len(), 1);
    assert_eq!(credits[0]["voucher_id"].as_i64(), Some(adv_voucher_id));
    assert_eq!(
        credits[0]["unapplied_amount"].as_str(),
        Some("100000000.0000")
    );

    // 5. Over-clear (150M > 100M) -> 422
    let over_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar-ap/clear")
            .cookie(cookie.clone())
            .set_json(json!({
                "partner_type": "SUPPLIER",
                "partner_id": supplier_id,
                "clearing_date": "2026-12-30",
                "idempotency_key": "clr-over-1",
                "items": [{
                    "settlement_voucher_id": adv_voucher_id,
                    "invoice_voucher_id": bill_voucher_id,
                    "amount": "150000000"
                }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(over_resp.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 6. Valid clear 100M -> 201 Created, replay -> 200 OK, payload mismatch -> 409 Conflict
    let clear_payload = json!({
        "partner_type": "SUPPLIER",
        "partner_id": supplier_id,
        "clearing_date": "2026-12-30",
        "idempotency_key": "clr-ok-1",
        "items": [{
            "settlement_voucher_id": adv_voucher_id,
            "invoice_voucher_id": bill_voucher_id,
            "amount": "100000000"
        }]
    });
    let clr_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar-ap/clear")
            .cookie(cookie.clone())
            .set_json(&clear_payload)
            .to_request(),
    )
    .await;
    assert_eq!(clr_resp.status(), StatusCode::CREATED);
    let clr_json: Value = test::read_body_json(clr_resp).await;
    assert_eq!(clr_json["replayed"].as_bool(), Some(false));
    assert_eq!(clr_json["total_cleared_vnd"].as_str(), Some("100000000"));

    let replay_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar-ap/clear")
            .cookie(cookie.clone())
            .set_json(&clear_payload)
            .to_request(),
    )
    .await;
    assert_eq!(replay_resp.status(), StatusCode::OK);
    let replay_json: Value = test::read_body_json(replay_resp).await;
    assert_eq!(replay_json["replayed"].as_bool(), Some(true));

    let conflict_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/treasury/ar-ap/clear")
            .cookie(cookie.clone())
            .set_json(json!({
                "partner_type": "SUPPLIER",
                "partner_id": supplier_id,
                "clearing_date": "2026-12-30",
                "idempotency_key": "clr-ok-1",
                "items": [{
                    "settlement_voucher_id": adv_voucher_id,
                    "invoice_voucher_id": bill_voucher_id,
                    "amount": "50000000"
                }]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(conflict_resp.status(), StatusCode::CONFLICT);

    // 7. Verify open invoice remaining is 100M, unapplied-credits is empty, and AP reconciled
    let open_resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!(
                "/api/v1/treasury/ar-ap/open-invoices?partner_type=SUPPLIER&partner_id={supplier_id}"
            ))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(open_resp.status(), StatusCode::OK);
    let open_list: Vec<Value> = test::read_body_json(open_resp).await;
    assert_eq!(open_list.len(), 1);
    assert_eq!(open_list[0]["open_amount"].as_str(), Some("100000000.0000"));

    let credits_after = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!(
                "/api/v1/treasury/ar-ap/unapplied-credits?partner_type=SUPPLIER&partner_id={supplier_id}"
            ))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let credits_after_list: Vec<Value> = test::read_body_json(credits_after).await;
    assert!(credits_after_list.is_empty());

    let summary_resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/treasury/ar-ap/summary")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(summary_resp.status(), StatusCode::OK);
    let summary: Value = test::read_body_json(summary_resp).await;
    assert_eq!(summary["ap_reconciled"].as_bool(), Some(true));
}
