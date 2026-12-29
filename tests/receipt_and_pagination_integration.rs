//! Live PostgreSQL HTTP contract tests for Goods Receipt Idempotency & Voucher Pagination.

use accounting::{
    config::AppConfig,
    configure_routes,
    firm::{
        auth::{ProviderRole, hash_password},
        db::{connect_control_pool, run_control_migrations},
    },
};
use actix_web::{App, http::StatusCode, test, web};
use rust_decimal::Decimal;
use serde_json::json;
use sqlx::{Executor, postgres::PgPoolOptions};

const MST: &str = "0999888777";
const DB_NAME: &str = "accounting_client_0999888777";

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn receipt_idempotency_and_voucher_pagination_contract() {
    let cfg = AppConfig::from_env();
    let control_pool = connect_control_pool(&cfg).await.expect("control pool");
    run_control_migrations(&control_pool)
        .await
        .expect("migrations");

    let base = cfg.control_database_url.rsplit_once('/').unwrap().0;
    let pg_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&format!("{base}/postgres"))
        .await
        .expect("pg");
    pg_pool
        .execute(format!("DROP DATABASE IF EXISTS {DB_NAME} WITH (FORCE)").as_str())
        .await
        .expect("drop");
    pg_pool
        .execute(format!("CREATE DATABASE {DB_NAME}").as_str())
        .await
        .expect("create");
    pg_pool.close().await;

    let pw = hash_password("TestPass@2026").expect("hash");
    sqlx::query(
        "INSERT INTO provider_users (username, password_hash, full_name, role, is_active)
         VALUES ('rcpt_admin', $1, 'Admin', $2, TRUE)
         ON CONFLICT (username) DO UPDATE SET password_hash = EXCLUDED.password_hash",
    )
    .bind(&pw)
    .bind(ProviderRole::Admin.as_str())
    .execute(&control_pool)
    .await
    .expect("user");

    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, 'Demo Receipt Co', 'ACTIVE', $2)
         ON CONFLICT (company_id) DO UPDATE SET status = 'ACTIVE', database_name = EXCLUDED.database_name",
    )
    .bind(MST)
    .bind(DB_NAME)
    .execute(&control_pool)
    .await
    .expect("client");

    let c_pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&format!("{base}/{DB_NAME}"))
        .await
        .expect("client pool");
    sqlx::migrate!("./migrations/client")
        .run(&c_pool)
        .await
        .expect("client migrations");

    sqlx::query(
        "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
         VALUES ($1, '2026-12', '2026-12-01', '2026-12-31', FALSE)",
    )
    .bind(MST)
    .execute(&c_pool)
    .await
    .expect("period");
    for (acc, name, nb) in [
        ("156", "Hang hoa", "DEBIT"),
        ("3388", "Phai tra khac", "CREDIT"),
    ] {
        sqlx::query(
            "INSERT INTO chart_of_accounts (account_code, company_id, name_vi, normal_balance) VALUES ($1, $2, $3, $4)",
        )
        .bind(acc)
        .bind(MST)
        .bind(name)
        .bind(nb)
        .execute(&c_pool)
        .await
        .expect("coa");
    }
    let wh_id: i64 = sqlx::query_scalar(
        "INSERT INTO warehouses (company_id, code, name) VALUES ($1, 'K1', 'Kho 1') RETURNING id",
    )
    .bind(MST)
    .fetch_one(&c_pool)
    .await
    .expect("wh");
    let item_id: i64 = sqlx::query_scalar(
        "INSERT INTO items (company_id, sku, name, uom, gl_inventory_account) VALUES ($1, 'SKU1', 'Item 1', 'CAI', '156') RETURNING id",
    )
    .bind(MST)
    .fetch_one(&c_pool)
    .await
    .expect("item");

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(control_pool.clone()))
            .app_data(web::Data::new(cfg.clone()))
            .configure(configure_routes),
    )
    .await;

    let login = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": "rcpt_admin", "password": "TestPass@2026" }))
            .to_request(),
    )
    .await;
    let cookie = login
        .response()
        .cookies()
        .next()
        .expect("cookie")
        .into_owned();
    let sw = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/firm/clients/{MST}/switch"))
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(sw.status(), StatusCode::OK);

    // 1. Blank idempotency_key -> 422
    let blank = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/receipts")
            .cookie(cookie.clone())
            .set_json(json!({ "warehouse_id": wh_id, "item_id": item_id, "movement_date": "2026-12-10", "qty": "5", "unit_cost": "1000", "idempotency_key": "  " }))
            .to_request(),
    )
    .await;
    assert_eq!(blank.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 2. First receipt -> 201, replay -> 200 (COUNT == 1), conflict -> 409
    let payload = json!({ "warehouse_id": wh_id, "item_id": item_id, "movement_date": "2026-12-10", "qty": "5", "unit_cost": "1000", "idempotency_key": "rcpt-idem-1" });
    let r1 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/receipts")
            .cookie(cookie.clone())
            .set_json(&payload)
            .to_request(),
    )
    .await;
    assert_eq!(r1.status(), StatusCode::CREATED);

    let r2 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/receipts")
            .cookie(cookie.clone())
            .set_json(&payload)
            .to_request(),
    )
    .await;
    assert_eq!(r2.status(), StatusCode::OK);

    let qty_on_hand: Decimal = sqlx::query_scalar(
        "SELECT qty_on_hand FROM inventory_balances WHERE company_id = $1 AND warehouse_id = $2 AND item_id = $3",
    )
    .bind(MST)
    .bind(wh_id)
    .bind(item_id)
    .fetch_one(&c_pool)
    .await
    .expect("bal");
    assert_eq!(qty_on_hand, Decimal::new(5, 0));

    let conflict = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/receipts")
            .cookie(cookie.clone())
            .set_json(json!({ "warehouse_id": wh_id, "item_id": item_id, "movement_date": "2026-12-10", "qty": "6", "unit_cost": "1000", "idempotency_key": "rcpt-idem-1" }))
            .to_request(),
    )
    .await;
    assert_eq!(conflict.status(), StatusCode::CONFLICT);

    // 3. Second receipt + paginated list_vouchers check
    let r3 = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/trading/receipts")
            .cookie(cookie.clone())
            .set_json(json!({ "warehouse_id": wh_id, "item_id": item_id, "movement_date": "2026-12-11", "qty": "2", "unit_cost": "1000", "idempotency_key": "rcpt-idem-2" }))
            .to_request(),
    )
    .await;
    assert_eq!(r3.status(), StatusCode::CREATED);

    let page1 = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/vouchers?limit=1&offset=0")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    assert_eq!(page1.status(), StatusCode::OK);
    assert_eq!(
        page1
            .headers()
            .get("X-Total-Count")
            .unwrap()
            .to_str()
            .unwrap(),
        "2"
    );
    let body1: Vec<serde_json::Value> = test::read_body_json(page1).await;
    assert_eq!(body1.len(), 1);

    let bad_page = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/accounting/vouchers?limit=0")
            .cookie(cookie)
            .to_request(),
    )
    .await;
    assert_eq!(bad_page.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
