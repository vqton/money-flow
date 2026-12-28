//! Cash Flow Statement (`B 03-DN`, Direct Method) per Circular 99/2025/TT-BTC & VAS 24.

use crate::{
    accounting_core::context::ActiveClient, config::AppConfig, error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::BTreeMap;

/// Query parameters for `GET /api/v1/reports/cash-flow`.
#[derive(Debug, Deserialize)]
pub struct CashFlowQuery {
    /// Start date inclusive (`YYYY-MM-DD`).
    pub from_date: NaiveDate,
    /// End date inclusive (`YYYY-MM-DD`).
    pub to_date: NaiveDate,
}

/// Single line item on `B 03-DN`.
#[derive(Debug, Clone, Serialize)]
pub struct CashFlowLineDto {
    /// Circular 99/2025/TT-BTC line code (`01`..`70`).
    pub code: String,
    /// Vietnamese statutory line name.
    pub name_vi: String,
    /// Net cash flow for the period.
    pub amount: Decimal,
}

/// Cash Flow Statement (`B 03-DN`) DTO.
#[derive(Debug, Serialize)]
pub struct CashFlowStatementDto {
    /// Start date.
    pub from_date: NaiveDate,
    /// End date.
    pub to_date: NaiveDate,
    /// Net cash flow from Operating Activities (`20`).
    pub operating_cash_flow: Decimal,
    /// Net cash flow from Investing Activities (`30`).
    pub investing_cash_flow: Decimal,
    /// Net cash flow from Financing Activities (`40`).
    pub financing_cash_flow: Decimal,
    /// Total net cash flow (`50 = 20 + 30 + 40`).
    pub net_cash_flow: Decimal,
    /// Cash & cash equivalents at beginning of period (`60`).
    pub opening_cash: Decimal,
    /// Cash & cash equivalents at end of period (`70 = 50 + 60`).
    pub closing_cash: Decimal,
    /// Whether `opening_cash + net_cash_flow == closing_cash`.
    pub is_reconciled: bool,
    /// Statutory `B 03-DN` lines.
    pub lines: Vec<CashFlowLineDto>,
}

fn is_cash_account(acc: &str) -> bool {
    acc.starts_with("111") || acc.starts_with("112") || acc.starts_with("113")
}

/// Classifies a non-cash counterpart line `(account_code, signed_cash_delta)` into a `B 03-DN` line code.
pub fn classify_cash_counterpart(acc: &str, cash_delta: Decimal) -> &'static str {
    if acc.starts_with("211")
        || acc.starts_with("212")
        || acc.starts_with("213")
        || acc.starts_with("217")
        || acc.starts_with("221")
        || acc.starts_with("222")
        || acc.starts_with("228")
        || acc.starts_with("241")
    {
        return if cash_delta < Decimal::ZERO {
            "21"
        } else {
            "22"
        };
    }
    if acc.starts_with("515") {
        return "27";
    }
    if acc.starts_with("411") {
        return if cash_delta >= Decimal::ZERO {
            "31"
        } else {
            "32"
        };
    }
    if acc.starts_with("341") {
        return if cash_delta >= Decimal::ZERO {
            "33"
        } else {
            "34"
        };
    }
    if acc.starts_with("421") {
        return "36";
    }
    if acc.starts_with("131")
        || acc.starts_with("511")
        || acc.starts_with("521")
        || acc.starts_with("3331")
    {
        return if cash_delta >= Decimal::ZERO {
            "01"
        } else {
            "07"
        };
    }
    if acc.starts_with("331")
        || acc.starts_with("15")
        || acc.starts_with("133")
        || acc.starts_with("632")
    {
        return if cash_delta <= Decimal::ZERO {
            "02"
        } else {
            "06"
        };
    }
    if acc.starts_with("334") {
        return "03";
    }
    if acc.starts_with("635") {
        return "04";
    }
    if acc.starts_with("3334") || acc.starts_with("821") {
        return "05";
    }
    if cash_delta >= Decimal::ZERO {
        "06"
    } else {
        "07"
    }
}

/// Computes `B 03-DN` Direct Method buckets from grouped `(voucher_id, account_code, debit, credit)` rows.
pub fn aggregate_cash_flow_lines(
    rows: &[(i64, String, Decimal, Decimal)],
) -> BTreeMap<&'static str, Decimal> {
    let mut by_voucher: BTreeMap<i64, Vec<(&str, Decimal)>> = BTreeMap::new();
    for (vid, acc, dr, cr) in rows {
        by_voucher
            .entry(*vid)
            .or_default()
            .push((acc.as_str(), *cr - *dr));
    }

    let mut buckets: BTreeMap<&'static str, Decimal> = BTreeMap::new();
    for lines in by_voucher.values() {
        let has_cash = lines.iter().any(|(a, _)| is_cash_account(a));
        if !has_cash {
            continue;
        }
        let non_cash: Vec<(&str, Decimal)> = lines
            .iter()
            .copied()
            .filter(|(a, _)| !is_cash_account(a))
            .collect();
        if non_cash.is_empty() {
            continue;
        }
        for (acc, cash_delta) in non_cash {
            if cash_delta == Decimal::ZERO {
                continue;
            }
            let code = classify_cash_counterpart(acc, cash_delta);
            *buckets.entry(code).or_insert(Decimal::ZERO) += cash_delta;
        }
    }
    buckets
}

/// Computes Cash Flow Statement (`B 03-DN`, Direct Method) for `[from_date, to_date]`.
pub async fn compute_cash_flow_for_range(
    pool: &PgPool,
    company_id: &str,
    from_date: NaiveDate,
    to_date: NaiveDate,
) -> Result<CashFlowStatementDto, ApiError> {
    if from_date > to_date {
        return Err(ApiError::UnprocessableEntity(
            "from_date must be <= to_date".to_string(),
        ));
    }

    let opening_cash: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED')
           AND v.posting_date < $2
           AND (l.account_code LIKE '111%' OR l.account_code LIKE '112%' OR l.account_code LIKE '113%')",
    )
    .bind(company_id)
    .bind(from_date)
    .fetch_one(pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let closing_cash: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED')
           AND v.posting_date <= $2
           AND (l.account_code LIKE '111%' OR l.account_code LIKE '112%' OR l.account_code LIKE '113%')",
    )
    .bind(company_id)
    .bind(to_date)
    .fetch_one(pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let rows = sqlx::query_as::<_, (i64, String, Decimal, Decimal)>(
        "SELECT l.voucher_id, l.account_code, l.debit, l.credit
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1
           AND v.status IN ('POSTED', 'REVERSED')
           AND v.posting_date BETWEEN $2 AND $3
           AND EXISTS (
               SELECT 1 FROM voucher_lines c
               WHERE c.voucher_id = v.id AND c.company_id = v.company_id
                 AND (c.account_code LIKE '111%' OR c.account_code LIKE '112%' OR c.account_code LIKE '113%')
           )
         ORDER BY l.voucher_id ASC, l.line_no ASC",
    )
    .bind(company_id)
    .bind(from_date)
    .bind(to_date)
    .fetch_all(pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let b = aggregate_cash_flow_lines(&rows);
    let get = |k: &str| b.get(k).copied().unwrap_or(Decimal::ZERO);

    let op = get("01") + get("02") + get("03") + get("04") + get("05") + get("06") + get("07");
    let inv = get("21") + get("22") + get("27");
    let fin = get("31") + get("32") + get("33") + get("34") + get("36");
    let net_cash_flow = op + inv + fin;
    let is_reconciled = opening_cash + net_cash_flow == closing_cash;

    let lines = vec![
        CashFlowLineDto {
            code: "01".into(),
            name_vi: "1. Tiền thu từ bán hàng, cung cấp dịch vụ và doanh thu khác".into(),
            amount: get("01"),
        },
        CashFlowLineDto {
            code: "02".into(),
            name_vi: "2. Tiền chi trả cho người cung cấp hàng hóa và dịch vụ".into(),
            amount: get("02"),
        },
        CashFlowLineDto {
            code: "03".into(),
            name_vi: "3. Tiền chi trả cho người lao động".into(),
            amount: get("03"),
        },
        CashFlowLineDto {
            code: "04".into(),
            name_vi: "4. Tiền lãi vay đã trả".into(),
            amount: get("04"),
        },
        CashFlowLineDto {
            code: "05".into(),
            name_vi: "5. Thuế thu nhập doanh nghiệp đã nộp".into(),
            amount: get("05"),
        },
        CashFlowLineDto {
            code: "06".into(),
            name_vi: "6. Tiền thu khác từ hoạt động kinh doanh".into(),
            amount: get("06"),
        },
        CashFlowLineDto {
            code: "07".into(),
            name_vi: "7. Tiền chi khác cho hoạt động kinh doanh".into(),
            amount: get("07"),
        },
        CashFlowLineDto {
            code: "20".into(),
            name_vi: "Lưu chuyển tiền thuần từ hoạt động kinh doanh".into(),
            amount: op,
        },
        CashFlowLineDto {
            code: "21".into(),
            name_vi: "1. Tiền chi để mua sắm, xây dựng TSCĐ".into(),
            amount: get("21"),
        },
        CashFlowLineDto {
            code: "22".into(),
            name_vi: "2. Tiền thu từ thanh lý, nhượng bán TSCĐ".into(),
            amount: get("22"),
        },
        CashFlowLineDto {
            code: "27".into(),
            name_vi: "7. Tiền thu lãi cho vay, cổ tức và lợi nhuận được chia".into(),
            amount: get("27"),
        },
        CashFlowLineDto {
            code: "30".into(),
            name_vi: "Lưu chuyển tiền thuần từ hoạt động đầu tư".into(),
            amount: inv,
        },
        CashFlowLineDto {
            code: "31".into(),
            name_vi: "1. Tiền thu từ phát hành cổ phiếu, nhận vốn góp".into(),
            amount: get("31"),
        },
        CashFlowLineDto {
            code: "32".into(),
            name_vi: "2. Tiền trả lại vốn góp cho các chủ sở hữu".into(),
            amount: get("32"),
        },
        CashFlowLineDto {
            code: "33".into(),
            name_vi: "3. Tiền thu từ đi vay".into(),
            amount: get("33"),
        },
        CashFlowLineDto {
            code: "34".into(),
            name_vi: "4. Tiền trả nợ gốc vay".into(),
            amount: get("34"),
        },
        CashFlowLineDto {
            code: "36".into(),
            name_vi: "6. Cổ tức, lợi nhuận đã trả cho chủ sở hữu".into(),
            amount: get("36"),
        },
        CashFlowLineDto {
            code: "40".into(),
            name_vi: "Lưu chuyển tiền thuần từ hoạt động tài chính".into(),
            amount: fin,
        },
        CashFlowLineDto {
            code: "50".into(),
            name_vi: "Lưu chuyển tiền thuần trong kỳ".into(),
            amount: net_cash_flow,
        },
        CashFlowLineDto {
            code: "60".into(),
            name_vi: "Tiền và tương đương tiền đầu kỳ".into(),
            amount: opening_cash,
        },
        CashFlowLineDto {
            code: "70".into(),
            name_vi: "Tiền và tương đương tiền cuối kỳ".into(),
            amount: closing_cash,
        },
    ];

    Ok(CashFlowStatementDto {
        from_date,
        to_date,
        operating_cash_flow: op,
        investing_cash_flow: inv,
        financing_cash_flow: fin,
        net_cash_flow,
        opening_cash,
        closing_cash,
        is_reconciled,
        lines,
    })
}

/// Returns Cash Flow Statement (`B 03-DN`, Direct Method) for `[from_date, to_date]`.
#[get("/api/v1/reports/cash-flow")]
pub async fn cash_flow_statement(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<CashFlowQuery>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let dto = compute_cash_flow_for_range(
        &client.pool,
        &client.company_id,
        query.from_date,
        query.to_date,
    )
    .await?;
    Ok(HttpResponse::Ok().json(dto))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregate_cash_flow_lines_conserves_cash_and_ignores_internal_transfers() {
        let rows = vec![
            // Capital contribution: Dr 1111 500 / Cr 4111 500 -> line 31 (+500)
            (1, "1111".into(), Decimal::new(500, 0), Decimal::ZERO),
            (1, "4111".into(), Decimal::ZERO, Decimal::new(500, 0)),
            // Internal bank deposit: Dr 1121 200 / Cr 1111 200 -> 0 net flow
            (2, "1121".into(), Decimal::new(200, 0), Decimal::ZERO),
            (2, "1111".into(), Decimal::ZERO, Decimal::new(200, 0)),
            // Cash sale: Dr 1111 110 / Cr 5111 100 / Cr 3331 10 -> line 01 (+110)
            (3, "1111".into(), Decimal::new(110, 0), Decimal::ZERO),
            (3, "5111".into(), Decimal::ZERO, Decimal::new(100, 0)),
            (3, "3331".into(), Decimal::ZERO, Decimal::new(10, 0)),
        ];
        let b = aggregate_cash_flow_lines(&rows);
        assert_eq!(
            b.get("31").copied().unwrap_or_default(),
            Decimal::new(500, 0)
        );
        assert_eq!(
            b.get("01").copied().unwrap_or_default(),
            Decimal::new(110, 0)
        );
        let total: Decimal = b.values().copied().sum();
        assert_eq!(total, Decimal::new(610, 0));
    }
}
