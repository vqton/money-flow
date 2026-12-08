//! Gate 2 adversarial HTTP tenant-isolation and malformed-payload probes against `apps/server`.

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

async fn send_raw(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    raw_body: Option<&str>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = bearer {
        builder = builder.header("Authorization", format!("Bearer {token}"));
    }
    let req = match raw_body {
        Some(payload) => builder
            .header("Content-Type", "application/json")
            .body(Body::from(payload.to_owned()))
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
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    (status, parsed)
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let raw = body.map(|v| v.to_string());
    send_raw(app, method, uri, bearer, raw.as_deref()).await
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
    assert_eq!(status, StatusCode::OK, "login {username}: {body}");
    body["token"].as_str().expect("token").to_owned()
}

#[tokio::test]
async fn cross_company_tenant_isolation_and_malformed_http_payloads() {
    let dir = tempdir().expect("tempdir");
    let cfg = SqliteConfig::default();

    let registry = RegistryStore::open(&dir.path().join("registry.db"), &cfg).expect("registry");
    let pool = Arc::new(ClientPool::new(&dir.path().join("clients"), 8, cfg).expect("client pool"));

    let cid_a = CompanyId(Uuid::from_u128(0xA000_0001));
    let cid_b = CompanyId(Uuid::from_u128(0xB000_0002));
    let cid_a_str = cid_a.0.to_string();
    let cid_b_str = cid_b.0.to_string();

    registry
        .register_company(&cid_a_str, "COMP-A", "Company A", "2027-07-01T00:00:00Z")
        .expect("reg A");
    registry
        .register_company(&cid_b_str, "COMP-B", "Company B", "2027-07-01T00:00:00Z")
        .expect("reg B");

    for cid in [cid_a, cid_b] {
        seed_company_gl(
            &pool,
            cid,
            AccountingRegime::Tt99_2025,
            "VND",
            None,
            default_coa_seed(AccountingRegime::Tt99_2025),
        )
        .expect("seed gl");
    }

    let sysadmin_id = Uuid::from_u128(0xAD10).to_string();
    registry
        .create_user(
            &sysadmin_id,
            "sysadmin",
            "System Admin",
            &sha256_hex("admin-pw"),
            true,
            "2027-07-01T00:00:00Z",
        )
        .expect("sysadmin");

    let app = build_app_from_stores(registry, Arc::clone(&pool), 3600);
    let sys_tok = login(&app, "sysadmin", "admin-pw").await;

    let (_, user_a_res) = send_json(
        &app,
        Method::POST,
        "/api/v1/admin/users",
        Some(&sys_tok),
        Some(json!({ "username": "user_a", "password": "pwA", "is_system_admin": false })),
    )
    .await;
    let user_a_id = user_a_res["user_id"].as_str().expect("user_a_id");

    let (_, user_b_res) = send_json(
        &app,
        Method::POST,
        "/api/v1/admin/users",
        Some(&sys_tok),
        Some(json!({ "username": "user_b", "password": "pwB", "is_system_admin": false })),
    )
    .await;
    let user_b_id = user_b_res["user_id"].as_str().expect("user_b_id");

    // Assign user_a -> Company A only; user_b -> Company B only.
    let (st_a, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/admin/assignments",
        Some(&sys_tok),
        Some(json!({ "user_id": user_a_id, "company_id": cid_a_str, "role": "ChiefAccountant" })),
    )
    .await;
    assert_eq!(st_a, StatusCode::NO_CONTENT);

    let (st_b, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/admin/assignments",
        Some(&sys_tok),
        Some(json!({ "user_id": user_b_id, "company_id": cid_b_str, "role": "ChiefAccountant" })),
    )
    .await;
    assert_eq!(st_b, StatusCode::NO_CONTENT);

    // Invalid role assignment via HTTP -> 400 VALIDATION_ERROR
    let (st_bad_role, bad_role_body) = send_json(
        &app,
        Method::POST,
        "/api/v1/admin/assignments",
        Some(&sys_tok),
        Some(json!({ "user_id": user_a_id, "company_id": cid_a_str, "role": "GodMode" })),
    )
    .await;
    assert_eq!(st_bad_role, StatusCode::BAD_REQUEST);
    assert_eq!(bad_role_body["code"], "VALIDATION_ERROR");

    let token_a = login(&app, "user_a", "pwA").await;
    let token_b = login(&app, "user_b", "pwB").await;

    // Seed real GL voucher + Cash bank account + Cash voucher in Company B as user_b.
    let (st_gl, gl_b) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{cid_b_str}/vouchers"),
        Some(&token_b),
        Some(json!({
            "voucher_type": "PKT",
            "posting_date": "2027-07-15",
            "description": "Comp B draft",
            "lines": [
                { "account_code": "1111", "debit": "500000", "credit": "0" },
                { "account_code": "5111", "debit": "0", "credit": "500000" }
            ]
        })),
    )
    .await;
    assert_eq!(st_gl, StatusCode::CREATED);
    let gl_vid_b = gl_b["id"].as_str().expect("gl_vid_b");

    let (st_bank, bank_b) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{cid_b_str}/cash/bank-accounts"),
        Some(&token_b),
        Some(json!({
            "bank_acc_no": "B-1121",
            "bank_name": "VCB",
            "currency_code": "VND",
            "gl_account_code": "1121"
        })),
    )
    .await;
    assert_eq!(st_bank, StatusCode::CREATED);
    let bank_id_b = bank_b["id"].as_str().expect("bank_id_b");

    let (st_cv, cv_b) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{cid_b_str}/cash/vouchers"),
        Some(&token_b),
        Some(json!({
            "kind": "PT",
            "cash_account_code": "1111",
            "counterpart_account_code": "5111",
            "orig_amount": "500000",
            "posting_date": "2027-07-15",
            "description": "Comp B PT"
        })),
    )
    .await;
    assert_eq!(st_cv, StatusCode::CREATED);
    let cash_vid_b = cv_b["id"].as_str().expect("cash_vid_b");

    // Cross-company isolation: Company A token calling ANY Company B route -> 403 FORBIDDEN!
    let cross_calls = vec![
        (
            Method::GET,
            format!("/api/v1/companies/{cid_b_str}/trial-balance?year=2027&month=7"),
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/companies/{cid_b_str}/vouchers"),
            Some(json!({
                "voucher_type": "PKT",
                "posting_date": "2027-07-15",
                "description": "Attack",
                "lines": [
                    { "account_code": "1111", "debit": "100", "credit": "0" },
                    { "account_code": "5111", "debit": "0", "credit": "100" }
                ]
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/companies/{cid_b_str}/vouchers/{gl_vid_b}/post"),
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/companies/{cid_b_str}/vouchers/{gl_vid_b}/void"),
            Some(json!({ "reason": "attack" })),
        ),
        (
            Method::POST,
            format!("/api/v1/companies/{cid_b_str}/periods/2027/7/close"),
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/companies/{cid_b_str}/periods/2027/7/reopen"),
            Some(json!({ "reason": "attack" })),
        ),
        (
            Method::GET,
            format!("/api/v1/companies/{cid_b_str}/cash/bank-accounts"),
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/companies/{cid_b_str}/cash/bank-accounts"),
            Some(json!({
                "bank_acc_no": "X-1121",
                "bank_name": "Attack Bank",
                "gl_account_code": "1121"
            })),
        ),
        (
            Method::GET,
            format!("/api/v1/companies/{cid_b_str}/cash/balance?account_code=1111"),
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/companies/{cid_b_str}/cash/vouchers"),
            Some(json!({
                "kind": "PT",
                "cash_account_code": "1111",
                "counterpart_account_code": "5111",
                "orig_amount": "1000",
                "posting_date": "2027-07-15",
                "description": "Attack PT"
            })),
        ),
        (
            Method::POST,
            format!("/api/v1/companies/{cid_b_str}/cash/vouchers/{cash_vid_b}/post"),
            None,
        ),
        (
            Method::POST,
            format!("/api/v1/companies/{cid_b_str}/cash/vouchers/{cash_vid_b}/void"),
            Some(json!({ "reason": "attack" })),
        ),
        (
            Method::POST,
            format!("/api/v1/companies/{cid_b_str}/cash/bank-statements/import"),
            Some(json!({
                "bank_account_id": bank_id_b,
                "lines": [{
                    "tx_date": "2027-07-15",
                    "is_credit": true,
                    "amount": "1000",
                    "description": "Attack import"
                }]
            })),
        ),
    ];

    for (method, uri, body) in cross_calls {
        let (st, resp_body) = send_json(&app, method.clone(), &uri, Some(&token_a), body).await;
        assert_eq!(st, StatusCode::FORBIDDEN, "expected 403 for {method} {uri}");
        assert_eq!(resp_body["code"], "FORBIDDEN", "{method} {uri}");
    }

    // Malformed UUID in path -> 400 BAD_REQUEST
    let (st_uuid, _) = send_json(
        &app,
        Method::GET,
        "/api/v1/companies/not-a-uuid/cash/bank-accounts",
        Some(&token_a),
        None,
    )
    .await;
    assert_eq!(st_uuid, StatusCode::BAD_REQUEST);

    let (st_tb_uuid, _) = send_json(
        &app,
        Method::GET,
        "/api/v1/companies/not-a-uuid/trial-balance?year=2027&month=7",
        Some(&token_a),
        None,
    )
    .await;
    assert_eq!(st_tb_uuid, StatusCode::BAD_REQUEST);

    // Malformed JSON syntax -> 400 BAD_REQUEST
    let (st_bad_json, _) = send_raw(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{cid_a_str}/cash/vouchers"),
        Some(&token_a),
        Some("{not_valid_json"),
    )
    .await;
    assert_eq!(st_bad_json, StatusCode::BAD_REQUEST);

    // JSON type mismatch (numeric orig_amount instead of string) -> 422 UNPROCESSABLE_ENTITY
    let (st_type_json, _) = send_raw(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{cid_a_str}/cash/vouchers"),
        Some(&token_a),
        Some(r#"{"kind":"PT","cash_account_code":"1111","counterpart_account_code":"5111","orig_amount":5000,"posting_date":"2027-07-15","description":"num"}"#),
    )
    .await;
    assert_eq!(st_type_json, StatusCode::UNPROCESSABLE_ENTITY);

    // Negative orig_amount -> 400 BAD_REQUEST (INVALID_VOUCHER)
    let (st_neg, neg_body) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{cid_a_str}/cash/vouchers"),
        Some(&token_a),
        Some(json!({
            "kind": "PT",
            "cash_account_code": "1111",
            "counterpart_account_code": "5111",
            "orig_amount": "-500",
            "posting_date": "2027-07-15",
            "description": "Negative"
        })),
    )
    .await;
    assert_eq!(st_neg, StatusCode::BAD_REQUEST);
    assert_eq!(neg_body["code"], "INVALID_VOUCHER");

    // Scientific notation -> 400 BAD_REQUEST (INVALID_VOUCHER)
    let (st_sci, sci_body) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{cid_a_str}/cash/vouchers"),
        Some(&token_a),
        Some(json!({
            "kind": "PT",
            "cash_account_code": "1111",
            "counterpart_account_code": "5111",
            "orig_amount": "1e6",
            "posting_date": "2027-07-15",
            "description": "Scientific"
        })),
    )
    .await;
    assert_eq!(st_sci, StatusCode::BAD_REQUEST);
    assert_eq!(sci_body["code"], "INVALID_VOUCHER");

    // Negative overdraft_limit -> 400 BAD_REQUEST (INVALID_VOUCHER)
    let (st_neg_od, neg_od_body) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/companies/{cid_a_str}/cash/bank-accounts"),
        Some(&token_a),
        Some(json!({
            "bank_acc_no": "OD-NEG",
            "bank_name": "ACB",
            "gl_account_code": "1121",
            "overdraft_limit": "-1"
        })),
    )
    .await;
    assert_eq!(st_neg_od, StatusCode::BAD_REQUEST);
    assert_eq!(neg_od_body["code"], "INVALID_VOUCHER");
}
