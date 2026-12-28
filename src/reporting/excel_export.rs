//! Statutory `.xlsx` Excel Exports for Vietnamese Accounting Books & Financial Statements.

use crate::{
    accounting_core::context::ActiveClient,
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
    reporting::{
        b01_dn::compute_balance_sheet_for_date, cash_flow::compute_cash_flow_for_range,
        compute_income_statement_for_period,
    },
};
use actix_web::{HttpResponse, get, web};
use chrono::NaiveDate;
use rust_decimal::{Decimal, prelude::ToPrimitive};
use rust_xlsxwriter::{Format, Workbook};
use serde::Deserialize;
use sqlx::PgPool;

/// Query parameters for `GET /api/v1/reports/excel/{book}`.
#[derive(Debug, Deserialize)]
pub struct ExcelExportQuery {
    /// Optional period code (`YYYY-MM`).
    #[serde(default)]
    pub period_code: Option<String>,
    /// Optional cut-off date (`YYYY-MM-DD`).
    #[serde(default)]
    pub as_of: Option<NaiveDate>,
    /// Optional account code filter (for `general-ledger`).
    #[serde(default)]
    pub account_code: Option<String>,
}

fn build_workbook_bytes(
    sheet_name: &str,
    title: &str,
    headers: &[&str],
    rows: &[Vec<ExcelCell>],
) -> Result<Vec<u8>, ApiError> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name(sheet_name)
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let bold = Format::new().set_bold();
    let num_fmt = Format::new().set_num_format("#,##0");

    ws.write_string_with_format(0, 0, title, &bold)
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    for (col, h) in headers.iter().enumerate() {
        ws.write_string_with_format(2, col as u16, *h, &bold)
            .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    for (r_idx, row) in rows.iter().enumerate() {
        let excel_row = (r_idx + 3) as u32;
        for (c_idx, cell) in row.iter().enumerate() {
            let col = c_idx as u16;
            match cell {
                ExcelCell::Text(s) => ws
                    .write_string(excel_row, col, s)
                    .map_err(|e| ApiError::Internal(e.to_string()))?,
                ExcelCell::Num(d) => {
                    let val = d.to_f64().unwrap_or(0.0);
                    ws.write_number_with_format(excel_row, col, val, &num_fmt)
                        .map_err(|e| ApiError::Internal(e.to_string()))?
                }
            };
        }
    }

    wb.save_to_buffer()
        .map_err(|e| ApiError::Internal(e.to_string()))
}

enum ExcelCell {
    Text(String),
    Num(Decimal),
}

/// Exports statutory books (`nkc`, `general-ledger`, `trial-balance`, `ar-ap`, `inventory-card`, `b01-dn`, `b02-dn`, `b03-dn`) to `.xlsx`.
#[get("/api/v1/reports/excel/{book}")]
pub async fn export_statutory_excel(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<String>,
    query: web::Query<ExcelExportQuery>,
) -> Result<HttpResponse, ApiError> {
    let book = path.into_inner();
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let today = chrono::Utc::now().date_naive();
    let period = query
        .period_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| today.format("%Y-%m").to_string());
    let as_of = query.as_of.unwrap_or(today);

    let (filename, bytes) = match book.as_str() {
        "nkc" => {
            let db_rows = sqlx::query_as::<_, (NaiveDate, String, String, String, Decimal, Decimal)>(
                "SELECT v.posting_date, v.voucher_number, v.description, l.account_code, l.debit, l.credit
                 FROM voucher_lines l
                 JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
                 WHERE l.company_id = $1 AND v.period_code = $2 AND v.status IN ('POSTED', 'REVERSED')
                 ORDER BY v.posting_date ASC, v.id ASC, l.line_no ASC",
            )
            .bind(&client.company_id)
            .bind(&period)
            .fetch_all(&client.pool)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

            let rows: Vec<Vec<ExcelCell>> = db_rows
                .into_iter()
                .map(|(d, num, desc, acc, dr, cr)| {
                    vec![
                        ExcelCell::Text(d.to_string()),
                        ExcelCell::Text(num),
                        ExcelCell::Text(desc),
                        ExcelCell::Text(acc),
                        ExcelCell::Num(dr),
                        ExcelCell::Num(cr),
                    ]
                })
                .collect();
            (
                format!("NhatKyChung_{period}.xlsx"),
                build_workbook_bytes(
                    "S03a-DN",
                    &format!("SỔ NHẬT KÝ CHUNG (Kỳ {period})"),
                    &[
                        "Ngày HT",
                        "Số CT",
                        "Diễn giải",
                        "Tài khoản",
                        "Phát sinh Nợ",
                        "Phát sinh Có",
                    ],
                    &rows,
                )?,
            )
        }
        "general-ledger" => {
            let acc_filter = query
                .account_code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let db_rows = sqlx::query_as::<_, (NaiveDate, String, String, String, Decimal, Decimal)>(
                "SELECT v.posting_date, v.voucher_number, v.description, l.account_code, l.debit, l.credit
                 FROM voucher_lines l
                 JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
                 WHERE l.company_id = $1 AND v.period_code = $2 AND v.status IN ('POSTED', 'REVERSED')
                   AND ($3::TEXT IS NULL OR l.account_code LIKE $3 || '%')
                 ORDER BY l.account_code ASC, v.posting_date ASC, v.id ASC",
            )
            .bind(&client.company_id)
            .bind(&period)
            .bind(acc_filter)
            .fetch_all(&client.pool)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

            let rows: Vec<Vec<ExcelCell>> = db_rows
                .into_iter()
                .map(|(d, num, desc, acc, dr, cr)| {
                    vec![
                        ExcelCell::Text(acc),
                        ExcelCell::Text(d.to_string()),
                        ExcelCell::Text(num),
                        ExcelCell::Text(desc),
                        ExcelCell::Num(dr),
                        ExcelCell::Num(cr),
                    ]
                })
                .collect();
            (
                format!("SoCai_{period}.xlsx"),
                build_workbook_bytes(
                    "S03b-DN",
                    &format!("SỔ CÁI TÀI KHOẢN (Kỳ {period})"),
                    &["Tài khoản", "Ngày HT", "Số CT", "Diễn giải", "Nợ", "Có"],
                    &rows,
                )?,
            )
        }
        "trial-balance" => {
            let db_rows = sqlx::query_as::<_, (String, String, Decimal, Decimal)>(
                "SELECT c.account_code, c.name_vi,
                        COALESCE(SUM(CASE WHEN v.id IS NOT NULL THEN l.debit ELSE 0 END), 0),
                        COALESCE(SUM(CASE WHEN v.id IS NOT NULL THEN l.credit ELSE 0 END), 0)
                 FROM chart_of_accounts c
                 LEFT JOIN voucher_lines l ON l.company_id = c.company_id AND l.account_code = c.account_code
                 LEFT JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
                   AND v.period_code = $2 AND v.status IN ('POSTED', 'REVERSED')
                 WHERE c.company_id = $1
                 GROUP BY c.account_code, c.name_vi
                 HAVING COALESCE(SUM(CASE WHEN v.id IS NOT NULL THEN l.debit ELSE 0 END), 0) <> 0
                     OR COALESCE(SUM(CASE WHEN v.id IS NOT NULL THEN l.credit ELSE 0 END), 0) <> 0
                 ORDER BY c.account_code ASC",
            )
            .bind(&client.company_id)
            .bind(&period)
            .fetch_all(&client.pool)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

            let rows: Vec<Vec<ExcelCell>> = db_rows
                .into_iter()
                .map(|(code, name, dr, cr)| {
                    vec![
                        ExcelCell::Text(code),
                        ExcelCell::Text(name),
                        ExcelCell::Num(dr),
                        ExcelCell::Num(cr),
                    ]
                })
                .collect();
            (
                format!("BangCanDoiTK_{period}.xlsx"),
                build_workbook_bytes(
                    "CDPS",
                    &format!("BẢNG CÂN ĐỐI TÀI KHOẢN (Kỳ {period})"),
                    &[
                        "Số hiệu TK",
                        "Tên tài khoản",
                        "Phát sinh Nợ",
                        "Phát sinh Có",
                    ],
                    &rows,
                )?,
            )
        }
        "ar-ap" => {
            let db_rows = sqlx::query_as::<_, (String, String, Decimal, Decimal)>(
                "SELECT a.partner_type, a.partner_id::TEXT,
                        SUM(CASE WHEN a.direction = 'INCREASE' THEN a.amount ELSE 0 END),
                        SUM(CASE WHEN a.direction = 'DECREASE' THEN a.amount ELSE 0 END)
                 FROM ar_ap_ledger a
                 JOIN vouchers v ON v.id = a.voucher_id AND v.company_id = a.company_id
                 WHERE a.company_id = $1
                   AND a.posting_date <= $2
                   AND v.status IN ('POSTED', 'REVERSED')
                   AND NOT (a.direction = 'INCREASE' AND COALESCE(v.correction_type, '') = 'FULL_REVERSAL')
                 GROUP BY a.partner_type, a.partner_id
                 ORDER BY a.partner_type ASC, a.partner_id ASC",
            )
            .bind(&client.company_id)
            .bind(as_of)
            .fetch_all(&client.pool)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

            let rows: Vec<Vec<ExcelCell>> = db_rows
                .into_iter()
                .map(|(ptype, pid, inc, dec)| {
                    vec![
                        ExcelCell::Text(ptype),
                        ExcelCell::Text(pid),
                        ExcelCell::Num(inc),
                        ExcelCell::Num(dec),
                        ExcelCell::Num(inc - dec),
                    ]
                })
                .collect();
            (
                format!("CongNo_{as_of}.xlsx"),
                build_workbook_bytes(
                    "CongNo_131_331",
                    &format!("TỔNG HỢP CÔNG NỢ 131/331 (Đến {as_of})"),
                    &[
                        "Loại",
                        "Mã đối tượng",
                        "Phát sinh tăng",
                        "Đã thanh toán",
                        "Còn lại",
                    ],
                    &rows,
                )?,
            )
        }
        "inventory-card" => {
            let db_rows = sqlx::query_as::<_, (NaiveDate, String, String, String, Decimal, Decimal, Decimal)>(
                "SELECT m.movement_date, m.movement_type, i.sku, i.name, m.qty, m.unit_cost, m.total_cost
                 FROM inventory_movements m
                 JOIN items i ON i.company_id = m.company_id AND i.id = m.item_id
                 WHERE m.company_id = $1 AND m.movement_date <= $2
                 ORDER BY m.movement_date ASC, m.id ASC",
            )
            .bind(&client.company_id)
            .bind(as_of)
            .fetch_all(&client.pool)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

            let rows: Vec<Vec<ExcelCell>> = db_rows
                .into_iter()
                .map(|(d, mtype, sku, name, qty, cost, total)| {
                    vec![
                        ExcelCell::Text(d.to_string()),
                        ExcelCell::Text(mtype),
                        ExcelCell::Text(sku),
                        ExcelCell::Text(name),
                        ExcelCell::Num(qty),
                        ExcelCell::Num(cost),
                        ExcelCell::Num(total),
                    ]
                })
                .collect();
            (
                format!("TheKho_{as_of}.xlsx"),
                build_workbook_bytes(
                    "S12-DN",
                    &format!("THẺ KHO / SỔ CHI TIẾT VẬT TƯ (Đến {as_of})"),
                    &[
                        "Ngày",
                        "Loại",
                        "Mã hàng",
                        "Tên hàng",
                        "Số lượng",
                        "Đơn giá",
                        "Thành tiền",
                    ],
                    &rows,
                )?,
            )
        }
        "b01-dn" => {
            let bs =
                compute_balance_sheet_for_date(&client.pool, &client.company_id, as_of).await?;
            let rows: Vec<Vec<ExcelCell>> = bs
                .lines
                .into_iter()
                .map(|l| {
                    vec![
                        ExcelCell::Text(l.code),
                        ExcelCell::Text(l.name_vi),
                        ExcelCell::Num(l.opening_amount),
                        ExcelCell::Num(l.closing_amount),
                    ]
                })
                .collect();
            (
                format!("B01_DN_{as_of}.xlsx"),
                build_workbook_bytes(
                    "B01-DN",
                    &format!("BÁO CÁO TÌNH HÌNH TÀI CHÍNH B 01-DN ({as_of})"),
                    &["Mã số", "Chỉ tiêu", "Số đầu năm", "Số cuối kỳ"],
                    &rows,
                )?,
            )
        }
        "b02-dn" => {
            let is = compute_income_statement_for_period(&client.pool, &client.company_id, &period)
                .await?;
            let rows = vec![
                vec![
                    ExcelCell::Text("01".into()),
                    ExcelCell::Text("Doanh thu bán hàng và CCDV".into()),
                    ExcelCell::Num(is.gross_revenue),
                ],
                vec![
                    ExcelCell::Text("02".into()),
                    ExcelCell::Text("Các khoản giảm trừ doanh thu".into()),
                    ExcelCell::Num(is.revenue_deductions),
                ],
                vec![
                    ExcelCell::Text("10".into()),
                    ExcelCell::Text("Doanh thu thuần".into()),
                    ExcelCell::Num(is.revenue),
                ],
                vec![
                    ExcelCell::Text("11".into()),
                    ExcelCell::Text("Giá vốn hàng bán".into()),
                    ExcelCell::Num(is.cogs),
                ],
                vec![
                    ExcelCell::Text("20".into()),
                    ExcelCell::Text("Lợi nhuận gộp".into()),
                    ExcelCell::Num(is.gross_profit),
                ],
                vec![
                    ExcelCell::Text("22".into()),
                    ExcelCell::Text("Doanh thu hoạt động tài chính".into()),
                    ExcelCell::Num(is.financial_income),
                ],
                vec![
                    ExcelCell::Text("23".into()),
                    ExcelCell::Text("Chi phí tài chính".into()),
                    ExcelCell::Num(is.financial_expenses),
                ],
                vec![
                    ExcelCell::Text("25".into()),
                    ExcelCell::Text("Chi phí bán hàng".into()),
                    ExcelCell::Num(is.selling_expenses),
                ],
                vec![
                    ExcelCell::Text("26".into()),
                    ExcelCell::Text("Chi phí quản lý doanh nghiệp".into()),
                    ExcelCell::Num(is.admin_expenses),
                ],
                vec![
                    ExcelCell::Text("30".into()),
                    ExcelCell::Text("Lợi nhuận thuần từ HĐKD".into()),
                    ExcelCell::Num(is.operating_profit),
                ],
                vec![
                    ExcelCell::Text("31".into()),
                    ExcelCell::Text("Thu nhập khác".into()),
                    ExcelCell::Num(is.other_income),
                ],
                vec![
                    ExcelCell::Text("32".into()),
                    ExcelCell::Text("Chi phí khác".into()),
                    ExcelCell::Num(is.other_expenses),
                ],
                vec![
                    ExcelCell::Text("51".into()),
                    ExcelCell::Text("Chi phí thuế TNDN".into()),
                    ExcelCell::Num(is.cit_expense),
                ],
                vec![
                    ExcelCell::Text("60".into()),
                    ExcelCell::Text("Lợi nhuận sau thuế TNDN".into()),
                    ExcelCell::Num(is.net_profit),
                ],
            ];
            (
                format!("B02_DN_{period}.xlsx"),
                build_workbook_bytes(
                    "B02-DN",
                    &format!("KẾT QUẢ HOẠT ĐỘNG KINH DOANH B 02-DN ({period})"),
                    &["Mã số", "Chỉ tiêu", "Kỳ này (VND)"],
                    &rows,
                )?,
            )
        }
        "b03-dn" => {
            let bs =
                compute_balance_sheet_for_date(&client.pool, &client.company_id, as_of).await?;
            let cf = compute_cash_flow_for_range(
                &client.pool,
                &client.company_id,
                bs.fiscal_year_start,
                as_of,
            )
            .await?;
            let rows: Vec<Vec<ExcelCell>> = cf
                .lines
                .into_iter()
                .map(|l| {
                    vec![
                        ExcelCell::Text(l.code),
                        ExcelCell::Text(l.name_vi),
                        ExcelCell::Num(l.amount),
                    ]
                })
                .collect();
            (
                format!("B03_DN_{as_of}.xlsx"),
                build_workbook_bytes(
                    "B03-DN",
                    &format!(
                        "LƯU CHUYỂN TIỀN TỆ B 03-DN ({} .. {as_of})",
                        bs.fiscal_year_start
                    ),
                    &["Mã số", "Chỉ tiêu", "Số tiền (VND)"],
                    &rows,
                )?,
            )
        }
        _ => {
            return Err(ApiError::UnprocessableEntity(
                "unsupported excel book".to_string(),
            ));
        }
    };

    Ok(HttpResponse::Ok()
        .content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
        .insert_header((
            "Content-Disposition",
            format!("attachment; filename=\"{filename}\""),
        ))
        .body(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_xlsx_zip_buffer() {
        let bytes = build_workbook_bytes(
            "Test",
            "Báo cáo thử nghiệm",
            &["Mã", "Số tiền"],
            &[vec![
                ExcelCell::Text("111".to_string()),
                ExcelCell::Num(Decimal::new(1_500_000, 0)),
            ]],
        )
        .expect("xlsx bytes");
        assert!(bytes.starts_with(b"PK"));
        assert!(bytes.len() > 500);
    }
}
