//! Idempotent CLI seeder for a realistic 2026 Vietnamese SME Demo Company (`0109998888`, TT 99/2025/TT-BTC),
//! posting all business data through validated Actix Web HTTP API endpoints.

use std::str::FromStr;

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
use sqlx::{
    Executor,
    postgres::{PgConnectOptions, PgPoolOptions},
};

const DEMO_MST: &str = "0109998888";
const DEMO_DB: &str = "accounting_client_0109998888";
const DEMO_NAME: &str = "Công ty TNHH Thương mại & Dịch vụ Minh Tâm";

fn ensure_local_pg_host(url: &str) -> Result<(), Box<dyn std::error::Error>> {
    let opts = PgConnectOptions::from_str(url)?;
    let host = opts
        .get_host()
        .trim_start_matches('[')
        .trim_end_matches(']');
    if !["127.0.0.1", "localhost", "::1"].contains(&host) {
        return Err(format!(
            "Refusing to run seed_demo_company against non-local PostgreSQL host '{host}'"
        )
        .into());
    }
    Ok(())
}

macro_rules! api_post {
    ($app:expr, $cookie:expr, $uri:expr, $payload:expr) => {{
        let resp = test::call_service(
            &$app,
            test::TestRequest::post()
                .uri($uri)
                .cookie($cookie.clone())
                .set_json($payload)
                .to_request(),
        )
        .await;
        let status = resp.status();
        let body = test::read_body(resp).await;
        if !status.is_success() {
            return Err(format!(
                "POST {} failed with {}: {}",
                $uri,
                status,
                String::from_utf8_lossy(&body)
            )
            .into());
        }
        if body.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice::<Value>(&body)?
        }
    }};
}

#[actix_web::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();
    let cfg = AppConfig::from_env();
    ensure_local_pg_host(&cfg.control_database_url)?;

    let control_pool = connect_control_pool(&cfg).await?;
    run_control_migrations(&control_pool).await?;

    let base = cfg
        .control_database_url
        .rsplit_once('/')
        .map(|(p, _)| p)
        .ok_or("invalid control_database_url")?;
    let admin_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&format!("{base}/postgres"))
        .await?;
    admin_pool
        .execute(format!("DROP DATABASE IF EXISTS {DEMO_DB} WITH (FORCE)").as_str())
        .await?;
    admin_pool.close().await;

    let seed_pass = std::env::var("SEED_DEV_PASSWORD").unwrap_or_else(|_| "DevPass@2026".into());
    let admin_user = "admin_dev";
    let hash = hash_password(&seed_pass)?;
    sqlx::query(
        "INSERT INTO provider_users (username, password_hash, full_name, role, is_active)
         VALUES ($1, $2, 'Demo Admin', 'ADMIN', TRUE)
         ON CONFLICT (username) DO UPDATE SET password_hash = EXCLUDED.password_hash, role = 'ADMIN', is_active = TRUE",
    )
    .bind(admin_user)
    .bind(&hash)
    .execute(&control_pool)
    .await?;

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(control_pool.clone()))
            .app_data(web::Data::new(cfg.clone()))
            .configure(configure_routes),
    )
    .await;

    let login_resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/auth/login")
            .set_json(json!({ "username": admin_user, "password": seed_pass }))
            .to_request(),
    )
    .await;
    if login_resp.status() != StatusCode::OK {
        return Err(format!("login failed for {admin_user}: {}", login_resp.status()).into());
    }
    let cookie = login_resp
        .response()
        .cookies()
        .next()
        .ok_or("missing session cookie")?
        .into_owned();

    // 1. Register, provision, activate & switch to Demo Company 0109998888
    let clients_resp = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/firm/clients")
            .cookie(cookie.clone())
            .to_request(),
    )
    .await;
    let clients: Vec<Value> = test::read_body_json(clients_resp).await;
    if !clients.iter().any(|x| x["company_id"] == DEMO_MST) {
        api_post!(
            app,
            cookie,
            "/api/v1/firm/clients",
            json!({ "company_id": DEMO_MST, "legal_name": DEMO_NAME })
        );
    }
    api_post!(
        app,
        cookie,
        &format!("/api/v1/firm/clients/{DEMO_MST}/provision"),
        json!({})
    );
    api_post!(
        app,
        cookie,
        &format!("/api/v1/firm/clients/{DEMO_MST}/activate"),
        json!({
            "regime_code": "TT99_2025",
            "fiscal_year_start_month": 1,
            "functional_currency": "VND",
            "wage_region": 1
        })
    );
    api_post!(
        app,
        cookie,
        &format!("/api/v1/firm/clients/{DEMO_MST}/switch"),
        json!({})
    );

    // 2. COA, Accounting Periods & Opening Balances
    api_post!(app, cookie, "/api/v1/accounting/accounts/seed", json!({}));
    api_post!(
        app,
        cookie,
        "/api/v1/accounting/periods",
        json!({ "period_code": "2026-11", "start_date": "2026-11-01", "end_date": "2026-11-30" })
    );
    api_post!(
        app,
        cookie,
        "/api/v1/accounting/periods",
        json!({ "period_code": "2026-12", "start_date": "2026-12-01", "end_date": "2026-12-31" })
    );
    api_post!(
        app,
        cookie,
        "/api/v1/accounting/opening-balances",
        json!({
            "posting_date": "2026-11-01",
            "rows": [
                { "code": "1111", "debit": "500000000", "credit": "0" },
                { "code": "1121", "debit": "2500000000", "credit": "0" },
                { "code": "211",  "debit": "400000000", "credit": "0" },
                { "code": "4111", "debit": "0", "credit": "3400000000" }
            ]
        })
    );

    // 3. Master Data (Departments, Employees, Customers, Suppliers, Warehouses, Items)
    let dept_bo = api_post!(
        app,
        cookie,
        "/api/v1/mdm/departments",
        json!({ "code": "BO", "name": "Phòng Hành chính - Kế toán", "default_expense_account": "642" })
    );
    let dept_kd = api_post!(
        app,
        cookie,
        "/api/v1/mdm/departments",
        json!({ "code": "KD", "name": "Phòng Kinh doanh", "default_expense_account": "641" })
    );
    for (code, name, dept, gross, ins, deps) in [
        (
            "NV-001",
            "Nguyễn Văn An",
            dept_bo["id"].as_i64(),
            "28000000",
            "28000000",
            1,
        ),
        (
            "NV-002",
            "Trần Thị Bình",
            dept_bo["id"].as_i64(),
            "22000000",
            "22000000",
            0,
        ),
        (
            "NV-003",
            "Lê Hoàng Cường",
            dept_kd["id"].as_i64(),
            "45000000",
            "30000000",
            2,
        ),
        (
            "NV-004",
            "Phạm Minh Dung",
            dept_kd["id"].as_i64(),
            "18000000",
            "18000000",
            1,
        ),
        (
            "NV-005",
            "Vũ Thị Hoa",
            dept_kd["id"].as_i64(),
            "15000000",
            "15000000",
            0,
        ),
    ] {
        api_post!(
            app,
            cookie,
            "/api/v1/mdm/employees",
            json!({
                "code": code,
                "full_name": name,
                "department_id": dept,
                "base_salary": gross,
                "insurance_salary": ins,
                "dependents_count": deps
            })
        );
    }

    let cust_1 = api_post!(
        app,
        cookie,
        "/api/v1/treasury/customers",
        json!({ "code": "KH-001", "name": "Công ty CP Công nghệ Sao Việt", "tax_code": "0102223333" })
    );
    let sup_1 = api_post!(
        app,
        cookie,
        "/api/v1/treasury/suppliers",
        json!({ "code": "NCC-001", "name": "Công ty TNHH Phân phối FPT", "tax_code": "0105556666" })
    );
    let wh_hn = api_post!(
        app,
        cookie,
        "/api/v1/trading/warehouses",
        json!({ "code": "KHO-HN", "name": "Kho Tổng Hà Nội" })
    );
    let item_1 = api_post!(
        app,
        cookie,
        "/api/v1/trading/items",
        json!({ "sku": "LAP-DELL-5440", "name": "Laptop Dell Latitude 5440", "uom": "Chiếc", "gl_inventory_account": "156" })
    );

    // 4. Period 2026-11: Payroll run, Closing entries & Close
    api_post!(
        app,
        cookie,
        "/api/v1/payroll/runs",
        json!({ "period_code": "2026-11", "idempotency_key": "demo-pay-2026-11" })
    );
    api_post!(
        app,
        cookie,
        "/api/v1/accounting/periods/2026-11/closing-entries",
        json!({})
    );
    api_post!(
        app,
        cookie,
        "/api/v1/accounting/periods/2026-11/close",
        json!({})
    );

    // 5. Period 2026-12: Purchase 8% -> Sale 8% -> Partial AR Receipt -> Direct Cash Out
    api_post!(
        app,
        cookie,
        "/api/v1/trading/purchase-invoices",
        json!({
            "supplier_id": sup_1["id"],
            "warehouse_id": wh_hn["id"],
            "posting_date": "2026-12-05",
            "vat_rate": "8",
            "description": "Mua 5 Laptop Dell Latitude 5440 (HĐ 1C26TAA-0000101)",
            "idempotency_key": "demo-pur-20261205",
            "invoice_serial": "1C26TAA",
            "invoice_no": "0000101",
            "invoice_date": "2026-12-05",
            "partner_tax_code": "0105556666",
            "lines": [{ "item_id": item_1["id"], "qty": "5", "unit_cost": "20000000" }]
        })
    );
    let sale = api_post!(
        app,
        cookie,
        "/api/v1/trading/sales",
        json!({
            "customer_id": cust_1["id"],
            "warehouse_id": wh_hn["id"],
            "item_id": item_1["id"],
            "posting_date": "2026-12-12",
            "qty": "4",
            "unit_price": "25000000",
            "vat_rate": "8",
            "description": "Bán 4 Laptop Dell cho Công ty Sao Việt (VAT 8%)",
            "idempotency_key": "demo-sale-20261212",
            "invoice_serial": "1C26TMT",
            "invoice_no": "0000001",
            "invoice_date": "2026-12-12",
            "partner_tax_code": "0102223333"
        })
    );
    api_post!(
        app,
        cookie,
        "/api/v1/treasury/ar/receipts",
        json!({
            "customer_id": cust_1["id"],
            "bank_account_code": "1121",
            "posting_date": "2026-12-15",
            "amount": "50000000",
            "description": "Thu tiền bán hàng đợt 1 từ Công ty Sao Việt",
            "idempotency_key": "demo-ar-rcpt-20261215",
            "allocations": [{ "invoice_voucher_id": sale["voucher"]["id"], "amount": "50000000" }]
        })
    );
    api_post!(
        app,
        cookie,
        "/api/v1/treasury/cash/transactions",
        json!({
            "tx_type": "BANK_OUT",
            "posting_date": "2026-12-20",
            "amount": "5000000",
            "vat_amount": "500000",
            "counterpart_account": "642",
            "description": "Chi phí dịch vụ Internet & Cloud tháng 12/2026",
            "idempotency_key": "demo-exp-20261220"
        })
    );

    println!(
        "Seeded Demo Company {DEMO_MST} ({DEMO_NAME}) -> DB {DEMO_DB} via HTTP API [2026-11 CLOSED, 2026-12 OPEN]"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::ensure_local_pg_host;

    #[test]
    fn seed_demo_company_allows_only_local_pg_hosts() {
        assert!(
            ensure_local_pg_host("postgres://dev:123456@127.0.0.1:5432/accounting_control").is_ok()
        );
        assert!(
            ensure_local_pg_host("postgres://dev:123456@localhost:5432/accounting_control").is_ok()
        );
        assert!(
            ensure_local_pg_host("postgres://dev:123456@[::1]:5432/accounting_control").is_ok()
        );
        assert!(
            ensure_local_pg_host(
                "postgres://dev:123456@db.prod.example.com:5432/accounting_control"
            )
            .is_err()
        );
    }
}
