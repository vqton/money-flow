//! End-to-end HTTP smoke test wiring `RegistryStore` + `ClientPool` via `build_app_from_stores`.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use domain::CompanyId;
use domain::gl::account::AccountingRegime;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use server::build_app_from_stores;
use sha2::{Digest, Sha256};
use store_sqlite::connection::SqliteConfig;
use store_sqlite::gl::{default_coa_seed, seed_company_gl};
use store_sqlite::pool::ClientPool;
use store_sqlite::registry::RegistryStore;
use tempfile::tempdir;
use tower::ServiceExt;
use uuid::Uuid;

fn sha256_hex(raw: &str) -> String {
    let digest = Sha256::digest(raw.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(out, "{b:02x}");
    }
    out
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = bearer {
        builder = builder.header("Authorization", format!("Bearer {token}"));
    }
    let req = match body {
        Some(payload) => builder
            .header("Content-Type", "application/json")
            .body(Body::from(payload.to_string()))
            .expect("request build"),
        None => builder.body(Body::empty()).expect("request build"),
    };

    let resp = app.clone().oneshot(req).await.expect("oneshot");
    let status = resp.status();
    let bytes = resp
        .into_body()
        .collect()
        .await
        .expect("collect body")
        .to_bytes();
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).expect("valid json response")
    };
    (status, parsed)
}

async fn login(app: &Router, username: &str, password: &str) -> String {
    let (status, body) = send_json(
        app,
        Method::POST,
        "/api/v1/auth/login",
        None,
        Some(json!({ "username": username, "password": password })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "login failed for {username}: {body}"
    );
    body["token"]
        .as_str()
        .expect("bearer token in login response")
        .to_owned()
}

#[tokio::test]
async fn server_http_smoke_end_to_end() {
    let dir = tempdir().expect("tempdir");
    let cfg = SqliteConfig::default();

    let registry = RegistryStore::open(&dir.path().join("registry.db"), &cfg).expect("registry");
    let pool = Arc::new(ClientPool::new(&dir.path().join("clients"), 8, cfg).expect("client pool"));

    let cid = CompanyId::new("0101234567");
    let cid_str = cid.to_string();
    registry
        .register_company(&cid_str, "PILOT-01", "Pilot Corp", "2027-07-01T00:00:00Z")
        .expect("register company");

    seed_company_gl(
        &pool,
        cid,
        AccountingRegime::Tt99_2025,
        "VND",
        None,
        default_coa_seed(AccountingRegime::Tt99_2025),
    )
    .expect("seed gl");

    // Seed initial SystemAdmin directly in registry so all other users/assignments go through HTTP.
    let sysadmin_id = Uuid::from_u128(0xAD01).to_string();
    registry
        .create_user(
            &sysadmin_id,
            "sysadmin",
            "System Admin",
            &sha256_hex("admin-pass"),
            true,
            "2027-07-01T00:00:00Z",
        )
        .expect("seed sysadmin");

    let app = build_app_from_stores(registry, Arc::clone(&pool), 3600);

    // 1. GET /health -> 200 OK
    let (status, health) = send_json(&app, Method::GET, "/health", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(health["status"], "ok");
    assert_eq!(health["service"], "money-flow");

    // Provision maker (ClientAccountant), checker (ChiefAccountant), and outsider (unassigned).
    let sysadmin_token = login(&app, "sysadmin", "admin-pass").await;

    let (status, maker_res) = send_json(
        &app,
        Method::POST,
        "/api/v1/admin/users",
        Some(&sysadmin_token),
        Some(json!({ "username": "maker", "password": "pw1", "is_system_admin": false })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let maker_id = maker_res["user_id"].as_str().expect("maker_id");

    let (status, checker_res) = send_json(
        &app,
        Method::POST,
        "/api/v1/admin/users",
        Some(&sysadmin_token),
        Some(json!({ "username": "checker", "password": "pw2", "is_system_admin": false })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let checker_id = checker_res["user_id"].as_str().expect("checker_id");

    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/admin/users",
        Some(&sysadmin_token),
        Some(json!({ "username": "outsider", "password": "pw3", "is_system_admin": false })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    // Invalid role assignment must fail with 400 VALIDATION_ERROR.
    let (status, bad_assign) = send_json(
        &app,
        Method::POST,
        "/api/v1/admin/assignments",
        Some(&sysadmin_token),
        Some(json!({ "user_id": maker_id, "company_id": cid_str, "role": "InvalidRole" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_assign["code"], "VALIDATION_ERROR");

    // Assign maker and checker; leave outsider unassigned.
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/admin/assignments",
        Some(&sysadmin_token),
        Some(json!({ "user_id": maker_id, "company_id": cid_str, "role": "ClientAccountant" })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/admin/assignments",
        Some(&sysadmin_token),
        Some(json!({ "user_id": checker_id, "company_id": cid_str, "role": "ChiefAccountant" })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // 2. POST /api/v1/auth/login for maker, checker, sysadmin, and outsider -> 200 OK
    let maker_token = login(&app, "maker", "pw1").await;
    let checker_token = login(&app, "checker", "pw2").await;
    let outsider_token = login(&app, "outsider", "pw3").await;

    // 3. Unauthenticated trial-balance -> 401; sysadmin & unassigned outsider -> 403
    let tb_url = format!("/api/v1/companies/{cid_str}/trial-balance?year=2027&month=7");
    let (status, body) = send_json(&app, Method::GET, &tb_url, None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "UNAUTHORIZED");

    let (status, body) = send_json(&app, Method::GET, &tb_url, Some(&sysadmin_token), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["code"], "FORBIDDEN");

    let (status, body) = send_json(&app, Method::GET, &tb_url, Some(&outsider_token), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["code"], "FORBIDDEN");

    // 4. POST /api/v1/companies/{cid}/vouchers as maker -> 201 CREATED (DRAFT)
    let vouchers_url = format!("/api/v1/companies/{cid_str}/vouchers");
    let (status, draft) = send_json(
        &app,
        Method::POST,
        &vouchers_url,
        Some(&maker_token),
        Some(json!({
            "voucher_type": "PKT",
            "posting_date": "2027-07-15",
            "description": "Cash sale revenue",
            "lines": [
                { "account_code": "1111", "debit": "500000", "credit": "0" },
                { "account_code": "5111", "debit": "0", "credit": "500000" }
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(draft["status"], "DRAFT");
    let vid = draft["id"].as_str().expect("voucher id");

    // 5. POST /api/v1/companies/{cid}/vouchers/{vid}/post as maker -> 403 FORBIDDEN (SoD & threshold)
    let post_url = format!("/api/v1/companies/{cid_str}/vouchers/{vid}/post");
    let (status, body) = send_json(&app, Method::POST, &post_url, Some(&maker_token), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["code"], "FORBIDDEN");

    // 6. POST /api/v1/companies/{cid}/vouchers/{vid}/post as checker -> 200 OK (POSTED)
    let (status, posted) =
        send_json(&app, Method::POST, &post_url, Some(&checker_token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(posted["status"], "POSTED");

    // 6b. GET /api/v1/companies/{cid}/vouchers -> 200 OK with exact Decimal totals
    let (status, list_body) =
        send_json(&app, Method::GET, &vouchers_url, Some(&checker_token), None).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "list_vouchers failed: {list_body:?}"
    );
    let listed = list_body.as_array().expect("vouchers array");
    let found = listed
        .iter()
        .find(|v| v["status"] == "POSTED")
        .expect("posted voucher in list");
    assert_eq!(found["status"], "POSTED");
    assert_eq!(found["total_debit"], "500000");
    assert_eq!(found["total_credit"], "500000");

    // 7. GET /api/v1/companies/{cid}/trial-balance?year=2027&month=7 as checker -> 200 OK
    let (status, tb_rows) = send_json(&app, Method::GET, &tb_url, Some(&checker_token), None).await;
    assert_eq!(status, StatusCode::OK);
    let rows = tb_rows.as_array().expect("trial balance array");
    let row_1111 = rows
        .iter()
        .find(|r| r["account_code"] == "1111")
        .expect("1111 row");
    assert_eq!(row_1111["debit_total"], "500000");
    assert_eq!(row_1111["credit_total"], "0");
    let row_5111 = rows
        .iter()
        .find(|r| r["account_code"] == "5111")
        .expect("5111 row");
    assert_eq!(row_5111["debit_total"], "0");
    assert_eq!(row_5111["credit_total"], "500000");

    // 8. Close 2027-07 as checker -> 200 OK; subsequent post in 2027-07 -> 422 PERIOD_CLOSED
    let close_url = format!("/api/v1/companies/{cid_str}/periods/2027/7/close");
    let (status, closed) =
        send_json(&app, Method::POST, &close_url, Some(&checker_token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(closed["is_closed"], true);

    let (status, draft_closed_period) = send_json(
        &app,
        Method::POST,
        &vouchers_url,
        Some(&maker_token),
        Some(json!({
            "voucher_type": "PKT",
            "posting_date": "2027-07-20",
            "description": "Late July voucher",
            "lines": [
                { "account_code": "1111", "debit": "100000", "credit": "0" },
                { "account_code": "5111", "debit": "0", "credit": "100000" }
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let vid_closed = draft_closed_period["id"].as_str().expect("closed draft id");

    let post_closed_url = format!("/api/v1/companies/{cid_str}/vouchers/{vid_closed}/post");
    let (status, body) = send_json(
        &app,
        Method::POST,
        &post_closed_url,
        Some(&checker_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "PERIOD_CLOSED");

    // 9. Cash & Bank flow in open period 2027-08:
    // 9a. Create bank account (1121)
    let bank_url = format!("/api/v1/companies/{cid_str}/cash/bank-accounts");
    let (status, bank) = send_json(
        &app,
        Method::POST,
        &bank_url,
        Some(&maker_token),
        Some(json!({
            "bank_acc_no": "0011223344",
            "bank_name": "Vietcombank",
            "currency_code": "VND",
            "gl_account_code": "1121"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let bank_id = bank["id"].as_str().expect("bank_account_id");

    // 9b. Create & post bank receipt (BC)
    let cash_vouchers_url = format!("/api/v1/companies/{cid_str}/cash/vouchers");
    let (status, bc_draft) = send_json(
        &app,
        Method::POST,
        &cash_vouchers_url,
        Some(&maker_token),
        Some(json!({
            "kind": "BC",
            "bank_account_id": bank_id,
            "cash_account_code": "1121",
            "counterpart_account_code": "131",
            "orig_amount": "2000000",
            "posting_date": "2027-08-05",
            "description": "Customer bank transfer",
            "invoice_ref": "INV-001"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let bc_id = bc_draft["id"].as_str().expect("bc id");

    let (status, bc_posted) = send_json(
        &app,
        Method::POST,
        &format!("{cash_vouchers_url}/{bc_id}/post"),
        Some(&checker_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(bc_posted["status"], "POSTED");

    // 9c. Negative cash PC exceeding 1111 balance (500000) -> 422 NEGATIVE_CASH_BALANCE
    let (status, pc_over_draft) = send_json(
        &app,
        Method::POST,
        &cash_vouchers_url,
        Some(&maker_token),
        Some(json!({
            "kind": "PC",
            "cash_account_code": "1111",
            "counterpart_account_code": "642",
            "orig_amount": "600000",
            "posting_date": "2027-08-10",
            "description": "Exceeds cash on hand"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let pc_over_id = pc_over_draft["id"].as_str().expect("pc over id");

    let (status, pc_over_err) = send_json(
        &app,
        Method::POST,
        &format!("{cash_vouchers_url}/{pc_over_id}/post"),
        Some(&checker_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(pc_over_err["code"], "NEGATIVE_CASH_BALANCE");

    // 9d. Seed 1111 via PT (10000000) and create + post PC >= 5,000,000 VND -> non-deductible flags
    let (status, pt_draft) = send_json(
        &app,
        Method::POST,
        &cash_vouchers_url,
        Some(&maker_token),
        Some(json!({
            "kind": "PT",
            "cash_account_code": "1111",
            "counterpart_account_code": "5111",
            "orig_amount": "10000000",
            "posting_date": "2027-08-10",
            "description": "Cash receipt seed"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let pt_id = pt_draft["id"].as_str().expect("pt id");

    let (status, pt_posted) = send_json(
        &app,
        Method::POST,
        &format!("{cash_vouchers_url}/{pt_id}/post"),
        Some(&checker_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(pt_posted["status"], "POSTED");

    let (status, pc_5m_draft) = send_json(
        &app,
        Method::POST,
        &cash_vouchers_url,
        Some(&maker_token),
        Some(json!({
            "kind": "PC",
            "cash_account_code": "1111",
            "counterpart_account_code": "642",
            "orig_amount": "5000000",
            "posting_date": "2027-08-10",
            "description": "Large cash payment >= 5M VND"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let pc_5m_id = pc_5m_draft["id"].as_str().expect("pc 5m id");

    let (status, pc_5m_posted) = send_json(
        &app,
        Method::POST,
        &format!("{cash_vouchers_url}/{pc_5m_id}/post"),
        Some(&checker_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(pc_5m_posted["status"], "POSTED");
    assert_eq!(pc_5m_posted["vat_deductible"], false);
    assert_eq!(pc_5m_posted["cit_deductible"], false);

    // Step 2: Period close requires ChiefAccountant (ClientAccountant gets 403 Forbidden).
    let (status, _body) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{cid_str}/periods/2027/8/close"),
        Some(&maker_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Step 2: Admin company backup & DB health (SystemAdmin only).
    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/admin/companies/{cid_str}/backup"),
        Some(&maker_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, backup) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/admin/companies/{cid_str}/backup"),
        Some(&sysadmin_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(backup["company_id"], cid_str);
    assert!(!backup["sha256"].as_str().unwrap_or("").is_empty());

    let (status, health) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/admin/companies/{cid_str}/health"),
        Some(&sysadmin_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(health["company_id"], cid_str);
    assert_eq!(health["integrity_ok"], true);
    assert!(health["schema_version"].as_i64().unwrap_or(0) >= 1);

    let (status, b03) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/companies/{cid_str}/reports/b03-dn"),
        Some(&maker_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(b03["closing_cash"].as_str().is_some());

    let (status, ob) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/companies/{cid_str}/opening-balances"),
        Some(&maker_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ob["is_locked"], true);
}
