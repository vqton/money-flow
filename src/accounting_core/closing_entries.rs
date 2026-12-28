//! Period-end Profit & Loss Closing Entries (`5xx/6xx/7xx/8xx -> 911 -> 4212`) (Wave 10.13).

use crate::{
    accounting_core::{
        VoucherLineInput, context::ActiveClient, foundation::ensure_open_period,
        vouchers::post_voucher_with_correction_in_tx,
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::PgPool;

/// Builds balanced double-entry closing lines transferring `5xx/6xx/7xx/8xx` net balances
/// (`debit - credit`) into `911` and net profit/loss from `911` into `4212`.
pub fn build_closing_entry_lines(
    balances: &[(String, Decimal)],
) -> (Vec<VoucherLineInput>, Decimal) {
    let mut lines = Vec::new();
    let mut net_profit = Decimal::ZERO;

    for (account_code, net_dc) in balances {
        if *net_dc == Decimal::ZERO {
            continue;
        }
        if *net_dc < Decimal::ZERO {
            // Credit balance (e.g. 5111, 515, 711): Dr <acc> / Cr 911
            let amt = -*net_dc;
            lines.push(VoucherLineInput {
                account_code: account_code.clone(),
                debit: amt,
                credit: Decimal::ZERO,
            });
            lines.push(VoucherLineInput {
                account_code: "911".to_string(),
                debit: Decimal::ZERO,
                credit: amt,
            });
            net_profit += amt;
        } else {
            // Debit balance (e.g. 521, 632, 641, 642, 811, 821): Dr 911 / Cr <acc>
            let amt = *net_dc;
            lines.push(VoucherLineInput {
                account_code: "911".to_string(),
                debit: amt,
                credit: Decimal::ZERO,
            });
            lines.push(VoucherLineInput {
                account_code: account_code.clone(),
                debit: Decimal::ZERO,
                credit: amt,
            });
            net_profit -= amt;
        }
    }

    if net_profit > Decimal::ZERO {
        lines.push(VoucherLineInput {
            account_code: "911".to_string(),
            debit: net_profit,
            credit: Decimal::ZERO,
        });
        lines.push(VoucherLineInput {
            account_code: "4212".to_string(),
            debit: Decimal::ZERO,
            credit: net_profit,
        });
    } else if net_profit < Decimal::ZERO {
        let loss = -net_profit;
        lines.push(VoucherLineInput {
            account_code: "4212".to_string(),
            debit: loss,
            credit: Decimal::ZERO,
        });
        lines.push(VoucherLineInput {
            account_code: "911".to_string(),
            debit: Decimal::ZERO,
            credit: loss,
        });
    }

    (lines, net_profit)
}

fn hash_closing_inputs(period_code: &str, balances: &[(String, Decimal)]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut feed = |bytes: &[u8]| {
        for &b in bytes {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x100000001b3);
    };
    feed(period_code.as_bytes());
    for (acc, bal) in balances {
        feed(acc.as_bytes());
        feed(bal.normalize().to_string().as_bytes());
    }
    format!("close-911-{period_code}-{h:016x}")
}

/// Posts period-end P&L closing entries (`5xx/6xx/7xx/8xx -> 911 -> 4212`) in an open period.
#[post("/api/v1/accounting/periods/{period_code}/closing-entries")]
pub async fn post_closing_entries(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError> {
    let period_code = path.into_inner();
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let end_date = sqlx::query_scalar::<_, NaiveDate>(
        "SELECT end_date FROM accounting_periods
         WHERE company_id = $1 AND period_code = $2 FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(&period_code)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("period {period_code} not found")))?;

    ensure_open_period(&mut tx, &client.company_id, end_date).await?;

    // Ensure 911 and 4212 exist idempotently for existing clients seeded before Wave 10.13.
    for (code, name) in [
        ("911", "Xác định kết quả kinh doanh"),
        ("4212", "Lợi nhuận sau thuế chưa phân phối năm nay"),
    ] {
        sqlx::query(
            "INSERT INTO chart_of_accounts (company_id, account_code, name_vi, normal_balance, is_active)
             VALUES ($1, $2, $3, 'CREDIT', TRUE) ON CONFLICT DO NOTHING",
        )
        .bind(&client.company_id)
        .bind(code)
        .bind(name)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    let rows = sqlx::query_as::<_, (String, Decimal)>(
        "SELECT l.account_code, COALESCE(SUM(l.debit - l.credit), 0) AS net_dc
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE v.company_id = $1
           AND v.period_code = $2
           AND v.status IN ('POSTED', 'REVERSED')
           AND l.account_code ~ '^[5678]'
         GROUP BY l.account_code
         HAVING COALESCE(SUM(l.debit - l.credit), 0) != 0
         ORDER BY l.account_code",
    )
    .bind(&client.company_id)
    .bind(&period_code)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (lines, net_profit) = build_closing_entry_lines(&rows);
    if lines.is_empty() {
        tx.commit()
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "period_code": period_code,
            "voucher": null,
            "net_profit": Decimal::ZERO,
            "replayed": false
        })));
    }

    let idem_key = hash_closing_inputs(&period_code, &rows);
    let desc = format!("Kết chuyển lãi lỗ cuối kỳ {period_code} (911 → 4212)");
    let (voucher, created) = post_voucher_with_correction_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        end_date,
        &desc,
        &idem_key,
        &lines,
        Some("ADJUSTMENT"),
    )
    .await?;

    if created {
        sqlx::query(
            "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id)
             VALUES ($1, $2, 'CLOSING_ENTRIES', 'accounting_period', $3)",
        )
        .bind(&client.company_id)
        .bind(user.user_id)
        .bind(&period_code)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "period_code": period_code,
        "voucher": voucher,
        "net_profit": net_profit,
        "replayed": !created
    })))
}

/// Computes period-end VAT netting amount: `min(max(0, input_1331_debit), max(0, output_3331_credit))`.
pub fn compute_vat_netting_amount(input_1331: Decimal, output_3331: Decimal) -> Decimal {
    if input_1331 <= Decimal::ZERO || output_3331 <= Decimal::ZERO {
        Decimal::ZERO
    } else {
        input_1331.min(output_3331)
    }
}

/// Posts period-end VAT netting (`Dr 3331 / Cr 1331`) for `min(output_3331, input_1331)` in an open period.
#[post("/api/v1/accounting/periods/{period_code}/vat-netting")]
pub async fn post_vat_netting(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError> {
    let period_code = path.into_inner();
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let end_date = sqlx::query_scalar::<_, NaiveDate>(
        "SELECT end_date FROM accounting_periods
         WHERE company_id = $1 AND period_code = $2 FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(&period_code)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("period {period_code} not found")))?;

    ensure_open_period(&mut tx, &client.company_id, end_date).await?;

    let input_1331: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE v.company_id = $1 AND v.posting_date <= $2 AND v.status IN ('POSTED', 'REVERSED')
           AND l.account_code LIKE '1331%'",
    )
    .bind(&client.company_id)
    .bind(end_date)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let output_3331: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.credit - l.debit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE v.company_id = $1 AND v.posting_date <= $2 AND v.status IN ('POSTED', 'REVERSED')
           AND l.account_code LIKE '3331%'",
    )
    .bind(&client.company_id)
    .bind(end_date)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let net_amount = compute_vat_netting_amount(input_1331, output_3331);
    if net_amount <= Decimal::ZERO {
        tx.commit()
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "period_code": period_code,
            "voucher": null,
            "netted_amount": Decimal::ZERO,
            "replayed": false
        })));
    }

    let lines = vec![
        VoucherLineInput {
            account_code: "3331".to_string(),
            debit: net_amount,
            credit: Decimal::ZERO,
        },
        VoucherLineInput {
            account_code: "1331".to_string(),
            debit: Decimal::ZERO,
            credit: net_amount,
        },
    ];
    let idem_key = format!("vat-net-{period_code}-{}", net_amount.normalize());
    let desc = format!("Khấu trừ thuế GTGT cuối kỳ {period_code} (3331 → 1331)");
    let (voucher, created) = post_voucher_with_correction_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        end_date,
        &desc,
        &idem_key,
        &lines,
        Some("ADJUSTMENT"),
    )
    .await?;

    if created {
        sqlx::query(
            "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id)
             VALUES ($1, $2, 'VAT_NETTING', 'accounting_period', $3)",
        )
        .bind(&client.company_id)
        .bind(user.user_id)
        .bind(&period_code)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "period_code": period_code,
        "voucher": voucher,
        "netted_amount": net_amount,
        "replayed": !created
    })))
}

/// Finalizes a fiscal year: requires all periods in `{year}` to be closed, transfers `4212 -> 4211`,
/// sets `is_year_closed = TRUE`, and records `CLOSE_FISCAL_YEAR` in `audit_logs` (`UC-14`).
#[post("/api/v1/accounting/fiscal-years/{year}/close")]
pub async fn close_fiscal_year(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError> {
    let year = path.into_inner();
    crate::firm::auth::require_chief_or_admin(&user)?;
    if year.len() != 4 || !year.chars().all(|c| c.is_ascii_digit()) {
        return Err(ApiError::UnprocessableEntity(
            "year must be a 4-digit year".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let periods = sqlx::query_as::<_, (String, NaiveDate, bool, bool)>(
        "SELECT period_code, end_date, is_closed, is_year_closed
         FROM accounting_periods
         WHERE company_id = $1 AND period_code LIKE $2
         ORDER BY end_date FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(format!("{year}-%"))
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if periods.is_empty() {
        return Err(ApiError::NotFound(format!("no periods found for {year}")));
    }
    if periods.iter().any(|(_, _, _, yc)| *yc) {
        return Err(ApiError::UnprocessableEntity(
            "FISCAL_YEAR_CLOSED".to_string(),
        ));
    }
    if periods.iter().any(|(_, _, closed, _)| !*closed) {
        return Err(ApiError::UnprocessableEntity(
            "OPEN_PERIODS_REMAIN".to_string(),
        ));
    }

    let (last_period_code, last_end_date, _, _) = periods.last().expect("non-empty").clone();

    let net_4212: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.credit - l.debit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE v.company_id = $1 AND v.posting_date <= $2 AND v.status IN ('POSTED', 'REVERSED')
           AND l.account_code = '4212'",
    )
    .bind(&client.company_id)
    .bind(last_end_date)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let mut voucher_id: Option<i64> = None;
    if net_4212 != Decimal::ZERO {
        let lines = if net_4212 > Decimal::ZERO {
            vec![
                VoucherLineInput {
                    account_code: "4212".to_string(),
                    debit: net_4212,
                    credit: Decimal::ZERO,
                },
                VoucherLineInput {
                    account_code: "4211".to_string(),
                    debit: Decimal::ZERO,
                    credit: net_4212,
                },
            ]
        } else {
            let loss = -net_4212;
            vec![
                VoucherLineInput {
                    account_code: "4211".to_string(),
                    debit: loss,
                    credit: Decimal::ZERO,
                },
                VoucherLineInput {
                    account_code: "4212".to_string(),
                    debit: Decimal::ZERO,
                    credit: loss,
                },
            ]
        };

        // Temporarily open last period inside locked tx to post the year-end 4212 -> 4211 entry.
        sqlx::query(
            "UPDATE accounting_periods SET is_closed = FALSE WHERE company_id = $1 AND period_code = $2",
        )
        .bind(&client.company_id)
        .bind(&last_period_code)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        let idem_key = format!("close-fy-{year}-{}", net_4212.normalize());
        let desc = format!("Kết chuyển lợi nhuận năm trước {year} (4212 → 4211)");
        let (voucher, _) = post_voucher_with_correction_in_tx(
            &client.pool,
            &mut tx,
            &client.company_id,
            user.user_id,
            last_end_date,
            &desc,
            &idem_key,
            &lines,
            Some("ADJUSTMENT"),
        )
        .await?;
        voucher_id = Some(voucher.id);

        sqlx::query(
            "UPDATE accounting_periods SET is_closed = TRUE WHERE company_id = $1 AND period_code = $2",
        )
        .bind(&client.company_id)
        .bind(&last_period_code)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    sqlx::query(
        "UPDATE accounting_periods SET is_year_closed = TRUE
         WHERE company_id = $1 AND period_code LIKE $2",
    )
    .bind(&client.company_id)
    .bind(format!("{year}-%"))
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id)
         VALUES ($1, $2, 'CLOSE_FISCAL_YEAR', 'fiscal_year', $3)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(&year)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "year": year,
        "is_year_closed": true,
        "transferred_4212_to_4211": net_4212,
        "voucher_id": voucher_id
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_entries_profit_case() {
        let balances = vec![
            ("5111".to_string(), Decimal::new(-1_000_000, 0)),
            ("632".to_string(), Decimal::new(600_000, 0)),
            ("642".to_string(), Decimal::new(100_000, 0)),
        ];
        let (lines, net) = build_closing_entry_lines(&balances);
        assert_eq!(net, Decimal::new(300_000, 0));
        let dr: Decimal = lines.iter().map(|l| l.debit).sum();
        let cr: Decimal = lines.iter().map(|l| l.credit).sum();
        assert_eq!(dr, cr);
        assert!(
            lines
                .iter()
                .any(|l| l.account_code == "4212" && l.credit == Decimal::new(300_000, 0))
        );
    }

    #[test]
    fn closing_entries_loss_case() {
        let balances = vec![
            ("5111".to_string(), Decimal::new(-200_000, 0)),
            ("632".to_string(), Decimal::new(350_000, 0)),
        ];
        let (lines, net) = build_closing_entry_lines(&balances);
        assert_eq!(net, Decimal::new(-150_000, 0));
        assert!(
            lines
                .iter()
                .any(|l| l.account_code == "4212" && l.debit == Decimal::new(150_000, 0))
        );
    }

    #[test]
    fn closing_entries_sales_deduction_521() {
        let balances = vec![
            ("5111".to_string(), Decimal::new(-500_000, 0)),
            ("521".to_string(), Decimal::new(50_000, 0)),
        ];
        let (lines, net) = build_closing_entry_lines(&balances);
        assert_eq!(net, Decimal::new(450_000, 0));
        assert!(
            lines
                .iter()
                .any(|l| l.account_code == "521" && l.credit == Decimal::new(50_000, 0))
        );
    }

    #[test]
    fn closing_entries_zero_balances_returns_empty() {
        let (lines, net) = build_closing_entry_lines(&[]);
        assert!(lines.is_empty());
        assert_eq!(net, Decimal::ZERO);
    }

    #[test]
    fn vat_netting_takes_min_of_positive_balances() {
        assert_eq!(
            compute_vat_netting_amount(Decimal::new(100_000, 0), Decimal::new(150_000, 0)),
            Decimal::new(100_000, 0)
        );
        assert_eq!(
            compute_vat_netting_amount(Decimal::new(200_000, 0), Decimal::new(80_000, 0)),
            Decimal::new(80_000, 0)
        );
        assert_eq!(
            compute_vat_netting_amount(Decimal::ZERO, Decimal::new(80_000, 0)),
            Decimal::ZERO
        );
    }
}
