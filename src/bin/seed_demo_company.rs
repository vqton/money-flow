//! Idempotent CLI seeder for a realistic 2026 Vietnamese SME Demo Company (`0109998888`, TT 99/2025/TT-BTC).

use accounting::{
    accounting_core::{
        VoucherLineInput,
        foundation::default_coa_seed,
        vouchers::{EInvoiceMeta, post_voucher_with_einvoice_in_tx},
    },
    config::AppConfig,
    firm::db::{connect_control_pool, run_control_migrations},
};
use std::str::FromStr;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::{
    Executor, PgPool,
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

#[tokio::main]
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
    let postgres_url = format!("{base}/postgres");
    let admin_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&postgres_url)
        .await?;

    admin_pool
        .execute(format!("DROP DATABASE IF EXISTS {DEMO_DB} WITH (FORCE)").as_str())
        .await?;
    admin_pool
        .execute(format!("CREATE DATABASE {DEMO_DB}").as_str())
        .await?;
    admin_pool.close().await;

    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name)
         VALUES ($1, $2, 'ACTIVE', $3)
         ON CONFLICT (company_id) DO UPDATE SET
           legal_name = EXCLUDED.legal_name,
           status = 'ACTIVE',
           database_name = EXCLUDED.database_name,
           updated_at = NOW()",
    )
    .bind(DEMO_MST)
    .bind(DEMO_NAME)
    .bind(DEMO_DB)
    .execute(&control_pool)
    .await?;

    let actor_id: i64 = sqlx::query_scalar("SELECT id FROM provider_users ORDER BY id ASC LIMIT 1")
        .fetch_optional(&control_pool)
        .await?
        .unwrap_or(1);

    let client_pool: PgPool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&format!("{base}/{DEMO_DB}"))
        .await?;
    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await?;

    // 1. Company profile, TT99 COA, and 2 periods (2026-11 closed, 2026-12 open)
    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES ($1, $2, 'TT99_2025', 1, 'VND')",
    )
    .bind(DEMO_MST)
    .bind(DEMO_NAME)
    .execute(&client_pool)
    .await?;

    for (code, name_vi, normal_balance) in default_coa_seed() {
        sqlx::query(
            "INSERT INTO chart_of_accounts (account_code, company_id, name_vi, normal_balance)
             VALUES ($1, $2, $3, $4) ON CONFLICT (account_code) DO NOTHING",
        )
        .bind(code)
        .bind(DEMO_MST)
        .bind(name_vi)
        .bind(normal_balance)
        .execute(&client_pool)
        .await?;
    }

    sqlx::query(
        "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
         VALUES ($1, '2026-11', '2026-11-01', '2026-11-30', FALSE),
                ($1, '2026-12', '2026-12-01', '2026-12-31', FALSE)",
    )
    .bind(DEMO_MST)
    .execute(&client_pool)
    .await?;

    // 2. Master Data: UOMs, Departments, Employees (2026 PIT 15.5M / 6.2M)
    for (code, name) in [("CAI", "Cái"), ("BO", "Bộ"), ("THUNG", "Thùng")] {
        sqlx::query("INSERT INTO uoms (company_id, code, name) VALUES ($1, $2, $3)")
            .bind(DEMO_MST)
            .bind(code)
            .bind(name)
            .execute(&client_pool)
            .await?;
    }

    let dept_kd: i64 = sqlx::query_scalar(
        "INSERT INTO departments (company_id, code, name, default_expense_account)
         VALUES ($1, 'KD', 'Phòng Kinh doanh', '641') RETURNING id",
    )
    .bind(DEMO_MST)
    .fetch_one(&client_pool)
    .await?;
    let dept_ql: i64 = sqlx::query_scalar(
        "INSERT INTO departments (company_id, code, name, default_expense_account)
         VALUES ($1, 'QLDN', 'Phòng Quản lý & Kế toán', '642') RETURNING id",
    )
    .bind(DEMO_MST)
    .fetch_one(&client_pool)
    .await?;

    for (code, name, dept, gross, ins, dep) in [
        (
            "NV-001",
            "Nguyễn Thị Lan",
            dept_kd,
            12_000_000_i64,
            10_000_000_i64,
            0,
        ),
        (
            "NV-002",
            "Trần Văn Minh",
            dept_kd,
            28_000_000_i64,
            20_000_000_i64,
            1,
        ),
        (
            "NV-003",
            "Lê Hoàng Anh",
            dept_ql,
            45_000_000_i64,
            30_000_000_i64,
            2,
        ),
    ] {
        sqlx::query(
            "INSERT INTO employees (company_id, code, full_name, department_id, base_salary, insurance_salary, dependents_count)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(DEMO_MST)
        .bind(code)
        .bind(name)
        .bind(dept)
        .bind(Decimal::new(gross, 0))
        .bind(Decimal::new(ins, 0))
        .bind(dep)
        .execute(&client_pool)
        .await?;
    }

    // 3. Partners, Bank Accounts, Warehouses, Items, Assets, Prepaid, FX
    let cust_1: i64 = sqlx::query_scalar(
        "INSERT INTO customers (company_id, code, name, tax_code)
         VALUES ($1, 'KH-001', 'Công ty CP Công nghệ Sao Việt', '0301112222') RETURNING id",
    )
    .bind(DEMO_MST)
    .fetch_one(&client_pool)
    .await?;
    sqlx::query(
        "INSERT INTO customers (company_id, code, name, tax_code)
         VALUES ($1, 'KH-002', 'Công ty TNHH Bán lẻ Á Đông', '0102223333'),
                ($1, 'KH-003', 'Công ty TNHH Đối tác Hai Chiều', '0103334444')",
    )
    .bind(DEMO_MST)
    .execute(&client_pool)
    .await?;

    let sup_1: i64 = sqlx::query_scalar(
        "INSERT INTO suppliers (company_id, code, name, tax_code)
         VALUES ($1, 'NCC-001', 'Công ty Phân phối Thiết bị Toàn Cầu', '0105556666') RETURNING id",
    )
    .bind(DEMO_MST)
    .fetch_one(&client_pool)
    .await?;
    sqlx::query(
        "INSERT INTO suppliers (company_id, code, name, tax_code)
         VALUES ($1, 'NCC-002', 'Công ty Vận tải Bắc Nam', '0307778888'),
                ($1, 'NCC-003', 'Công ty TNHH Đối tác Hai Chiều', '0103334444')",
    )
    .bind(DEMO_MST)
    .execute(&client_pool)
    .await?;

    sqlx::query(
        "INSERT INTO bank_accounts (company_id, account_number, bank_name, gl_account_code)
         VALUES ($1, '0011001234567', 'Vietcombank SGD (VND)', '1121'),
                ($1, '2151000999888', 'BIDV USD (Ngoại tệ)', '1122')",
    )
    .bind(DEMO_MST)
    .execute(&client_pool)
    .await?;

    let wh_hn: i64 = sqlx::query_scalar(
        "INSERT INTO warehouses (company_id, code, name)
         VALUES ($1, 'KHO-HN', 'Kho Hà Nội') RETURNING id",
    )
    .bind(DEMO_MST)
    .fetch_one(&client_pool)
    .await?;
    sqlx::query(
        "INSERT INTO warehouses (company_id, code, name) VALUES ($1, 'KHO-HCM', 'Kho TP.HCM')",
    )
    .bind(DEMO_MST)
    .execute(&client_pool)
    .await?;

    let item_1: i64 = sqlx::query_scalar(
        "INSERT INTO items (company_id, sku, name, uom, gl_inventory_account)
         VALUES ($1, 'SP-LAP01', 'Laptop Dell Latitude 5440', 'CAI', '156') RETURNING id",
    )
    .bind(DEMO_MST)
    .fetch_one(&client_pool)
    .await?;
    let item_2: i64 = sqlx::query_scalar(
        "INSERT INTO items (company_id, sku, name, uom, gl_inventory_account)
         VALUES ($1, 'SP-MON01', 'Màn hình Dell UltraSharp 27', 'CAI', '156') RETURNING id",
    )
    .bind(DEMO_MST)
    .fetch_one(&client_pool)
    .await?;

    sqlx::query(
        "INSERT INTO fixed_assets (company_id, code, name, asset_account, accum_account, expense_account, original_cost, accumulated_depreciation, useful_life_months, start_date)
         VALUES ($1, 'TSCD-01', 'Hệ thống máy chủ Dell', '211', '214', '642', 36000000, 10000000, 36, '2026-02-01'),
                ($1, 'TSCD-02', 'Xe tải giao hàng 1.5T', '211', '214', '641', 324000000, 50000000, 60, '2026-03-01')",
    )
    .bind(DEMO_MST)
    .execute(&client_pool)
    .await?;

    sqlx::query(
        "INSERT INTO prepaid_expenses (company_id, code, name, prepaid_account, expense_account, total_amount, amortized_amount, useful_life_months, start_date)
         VALUES ($1, 'CPTT-01', 'Tiền thuê văn phòng 12 tháng', '242', '642', 24000000, 0, 12, '2026-12-01')",
    )
    .bind(DEMO_MST)
    .execute(&client_pool)
    .await?;

    sqlx::query(
        "INSERT INTO exchange_rates (company_id, currency_code, rate_date, rate)
         VALUES ($1, 'USD', '2026-12-01', 25000), ($1, 'USD', '2026-12-31', 25450)",
    )
    .bind(DEMO_MST)
    .execute(&client_pool)
    .await?;

    // 4. Balanced Opening Balances on 2026-11-30 (Assets = Liabilities + Equity = 2,009,000,000)
    let ob_date = NaiveDate::from_ymd_opt(2026, 11, 30).expect("valid constant date");
    let d = |v: i64| Decimal::new(v, 0);
    let mut tx = client_pool.begin().await?;
    let (ob_voucher, _) = post_voucher_with_einvoice_in_tx(
        &client_pool,
        &mut tx,
        DEMO_MST,
        actor_id,
        ob_date,
        "Số dư đầu kỳ chuyển sang tháng 12/2026",
        "demo-ob-20261130",
        &[
            VoucherLineInput {
                account_code: "1111".into(),
                debit: d(150_000_000),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "1121".into(),
                debit: d(850_000_000),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "1122".into(),
                debit: d(50_000_000),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "131".into(),
                debit: d(220_000_000),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "1331".into(),
                debit: d(15_000_000),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "156".into(),
                debit: d(400_000_000),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "211".into(),
                debit: d(360_000_000),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "214".into(),
                debit: Decimal::ZERO,
                credit: d(60_000_000),
            },
            VoucherLineInput {
                account_code: "242".into(),
                debit: d(24_000_000),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "331".into(),
                debit: Decimal::ZERO,
                credit: d(180_000_000),
            },
            VoucherLineInput {
                account_code: "3334".into(),
                debit: Decimal::ZERO,
                credit: d(9_000_000),
            },
            VoucherLineInput {
                account_code: "334".into(),
                debit: Decimal::ZERO,
                credit: d(20_000_000),
            },
            VoucherLineInput {
                account_code: "341".into(),
                debit: Decimal::ZERO,
                credit: d(200_000_000),
            },
            VoucherLineInput {
                account_code: "4111".into(),
                debit: Decimal::ZERO,
                credit: d(1_500_000_000),
            },
            VoucherLineInput {
                account_code: "4211".into(),
                debit: Decimal::ZERO,
                credit: d(100_000_000),
            },
        ],
        None,
    )
    .await?;

    sqlx::query(
        "INSERT INTO inventory_balances (company_id, warehouse_id, item_id, qty_on_hand, total_value)
         VALUES ($1, $2, $3, 15, 300000000), ($1, $2, $4, 10, 100000000)",
    )
    .bind(DEMO_MST)
    .bind(wh_hn)
    .bind(item_1)
    .bind(item_2)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost, voucher_id)
         VALUES ($1, $2, $3, 'RECEIPT', $5, 15, 20000000, 300000000, $6),
                ($1, $2, $4, 'RECEIPT', $5, 10, 10000000, 100000000, $6)",
    )
    .bind(DEMO_MST)
    .bind(wh_hn)
    .bind(item_1)
    .bind(item_2)
    .bind(ob_date)
    .bind(ob_voucher.id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
         VALUES ($1, 'CUSTOMER', $2, $4, $5, 220000000, 'INCREASE'),
                ($1, 'SUPPLIER', $3, $4, $5, 180000000, 'INCREASE')",
    )
    .bind(DEMO_MST)
    .bind(cust_1)
    .bind(sup_1)
    .bind(ob_voucher.id)
    .bind(ob_date)
    .execute(&mut *tx)
    .await?;

    // Lock 2026-11 after opening balances
    sqlx::query(
        "UPDATE accounting_periods SET is_closed = TRUE WHERE company_id = $1 AND period_code = '2026-11'",
    )
    .bind(DEMO_MST)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    // 5. Realistic 2026-12 transactions (Purchase+VAT, Sale+COGS+VAT8%, Cash Receipt, Expense)
    let mut tx2 = client_pool.begin().await?;
    let pur_date = NaiveDate::from_ymd_opt(2026, 12, 5).expect("valid constant date");
    let (pur_v, _) = post_voucher_with_einvoice_in_tx(
        &client_pool,
        &mut tx2,
        DEMO_MST,
        actor_id,
        pur_date,
        "Mua 5 Laptop Dell Latitude 5440 (HĐ 1C26TAA-0000101)",
        "demo-pur-20261205",
        &[
            VoucherLineInput {
                account_code: "156".into(),
                debit: d(100_000_000),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "1331".into(),
                debit: d(10_000_000),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "331".into(),
                debit: Decimal::ZERO,
                credit: d(110_000_000),
            },
        ],
        Some(&EInvoiceMeta {
            invoice_serial: Some("1C26TAA".into()),
            invoice_no: Some("0000101".into()),
            invoice_date: Some(pur_date),
            partner_tax_code: Some("0105556666".into()),
        }),
    )
    .await?;
    sqlx::query(
        "UPDATE inventory_balances SET qty_on_hand = qty_on_hand + 5, total_value = total_value + 100000000
         WHERE company_id = $1 AND warehouse_id = $2 AND item_id = $3",
    )
    .bind(DEMO_MST)
    .bind(wh_hn)
    .bind(item_1)
    .execute(&mut *tx2)
    .await?;
    sqlx::query(
        "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost, voucher_id)
         VALUES ($1, $2, $3, 'RECEIPT', $4, 5, 20000000, 100000000, $5)",
    )
    .bind(DEMO_MST)
    .bind(wh_hn)
    .bind(item_1)
    .bind(pur_date)
    .bind(pur_v.id)
    .execute(&mut *tx2)
    .await?;
    sqlx::query(
        "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
         VALUES ($1, 'SUPPLIER', $2, $3, $4, 110000000, 'INCREASE')",
    )
    .bind(DEMO_MST)
    .bind(sup_1)
    .bind(pur_v.id)
    .bind(pur_date)
    .execute(&mut *tx2)
    .await?;

    let sale_date = NaiveDate::from_ymd_opt(2026, 12, 12).expect("valid constant date");
    let (sale_v, _) = post_voucher_with_einvoice_in_tx(
        &client_pool,
        &mut tx2,
        DEMO_MST,
        actor_id,
        sale_date,
        "Bán 4 Laptop Dell cho Công ty Sao Việt (VAT 8%)",
        "demo-sale-20261212",
        &[
            VoucherLineInput {
                account_code: "131".into(),
                debit: d(108_000_000),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "5111".into(),
                debit: Decimal::ZERO,
                credit: d(100_000_000),
            },
            VoucherLineInput {
                account_code: "3331".into(),
                debit: Decimal::ZERO,
                credit: d(8_000_000),
            },
            VoucherLineInput {
                account_code: "632".into(),
                debit: d(80_000_000),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "156".into(),
                debit: Decimal::ZERO,
                credit: d(80_000_000),
            },
        ],
        Some(&EInvoiceMeta {
            invoice_serial: Some("1C26TMT".into()),
            invoice_no: Some("0000051".into()),
            invoice_date: Some(sale_date),
            partner_tax_code: Some("0301112222".into()),
        }),
    )
    .await?;
    sqlx::query(
        "UPDATE inventory_balances SET qty_on_hand = qty_on_hand - 4, total_value = total_value - 80000000
         WHERE company_id = $1 AND warehouse_id = $2 AND item_id = $3",
    )
    .bind(DEMO_MST)
    .bind(wh_hn)
    .bind(item_1)
    .execute(&mut *tx2)
    .await?;
    sqlx::query(
        "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost, voucher_id)
         VALUES ($1, $2, $3, 'ISSUE', $4, 4, 20000000, 80000000, $5)",
    )
    .bind(DEMO_MST)
    .bind(wh_hn)
    .bind(item_1)
    .bind(sale_date)
    .bind(sale_v.id)
    .execute(&mut *tx2)
    .await?;
    sqlx::query(
        "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
         VALUES ($1, 'CUSTOMER', $2, $3, $4, 108000000, 'INCREASE')",
    )
    .bind(DEMO_MST)
    .bind(cust_1)
    .bind(sale_v.id)
    .bind(sale_date)
    .execute(&mut *tx2)
    .await?;

    let exp_date = NaiveDate::from_ymd_opt(2026, 12, 18).expect("valid constant date");
    post_voucher_with_einvoice_in_tx(
        &client_pool,
        &mut tx2,
        DEMO_MST,
        actor_id,
        exp_date,
        "Chi phí dịch vụ Internet & Điện văn phòng T12",
        "demo-exp-20261218",
        &[
            VoucherLineInput {
                account_code: "642".into(),
                debit: d(5_000_000),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "1331".into(),
                debit: d(500_000),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "1121".into(),
                debit: Decimal::ZERO,
                credit: d(5_500_000),
            },
        ],
        Some(&EInvoiceMeta {
            invoice_serial: Some("1K26TVN".into()),
            invoice_no: Some("0088112".into()),
            invoice_date: Some(exp_date),
            partner_tax_code: Some("0307778888".into()),
        }),
    )
    .await?;

    tx2.commit().await?;
    println!(
        "Seeded Demo Company {DEMO_MST} ({DEMO_NAME}) -> DB {DEMO_DB} [2026-11 CLOSED, 2026-12 OPEN]"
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
