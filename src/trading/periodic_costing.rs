//! Month-end periodic weighted-average COGS recalculation and inventory revaluation (Wave 10.11).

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
use serde::Deserialize;
use sqlx::PgPool;
use std::collections::BTreeMap;

/// Input quantities and values for one item in a periodic weighted-average costing run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeriodicCostInput {
    /// Item ID.
    pub item_id: i64,
    /// Item SKU.
    pub sku: String,
    /// Item inventory GL control account (e.g. `156`).
    pub gl_inventory_account: String,
    /// Opening quantity at the start of the period.
    pub opening_qty: Decimal,
    /// Opening inventory value at the start of the period.
    pub opening_value: Decimal,
    /// Eligible posted receipt quantity in the period.
    pub receipt_qty: Decimal,
    /// Eligible posted receipt value (including VAS 02 freight) in the period.
    pub receipt_value: Decimal,
    /// Eligible posted purchase-return quantity in the period (at original receipt cost).
    pub return_qty: Decimal,
    /// Eligible posted purchase-return value in the period (at original receipt cost).
    pub return_value: Decimal,
    /// Eligible posted issue quantity in the period.
    pub issue_qty: Decimal,
    /// Sum of provisional `total_cost` recorded on period `ISSUE` movements.
    pub provisional_issue_value: Decimal,
    /// Net `632` variance (`debit - credit`) already posted by `RETURN_OUT` vouchers in the period.
    pub return_variance_632: Decimal,
    /// Sum of `delta_cogs` already posted by prior recalculation runs in the same period.
    pub prior_adjustment_delta: Decimal,
}

/// Output valuation and COGS delta for one item in a periodic weighted-average costing run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeriodicCostResult {
    /// Item ID.
    pub item_id: i64,
    /// Item SKU.
    pub sku: String,
    /// Item inventory GL control account.
    pub gl_inventory_account: String,
    /// Opening quantity.
    pub opening_qty: Decimal,
    /// Opening value.
    pub opening_value: Decimal,
    /// Receipt quantity.
    pub receipt_qty: Decimal,
    /// Receipt value.
    pub receipt_value: Decimal,
    /// Purchase return quantity.
    pub return_qty: Decimal,
    /// Purchase return value.
    pub return_value: Decimal,
    /// Issue quantity.
    pub issue_qty: Decimal,
    /// Provisional issue COGS.
    pub provisional_issue_value: Decimal,
    /// Target revalued issue COGS at monthly weighted average.
    pub revalued_issue_value: Decimal,
    /// Prior adjustment delta already posted in this period.
    pub prior_adjustment_delta: Decimal,
    /// Net incremental COGS adjustment (`revalued - provisional - prior_delta`).
    pub delta_cogs: Decimal,
    /// Monthly company-wide weighted-average unit cost.
    pub weighted_avg_cost: Decimal,
    /// Ending quantity (`opening + receipt - return - issue`).
    pub ending_qty: Decimal,
    /// Ending inventory value (`available_value - revalued_issue_value`).
    pub ending_value: Decimal,
}

/// Computes company-wide periodic weighted-average cost, revalued COGS, delta, and ending valuation.
pub fn compute_periodic_item_cost(
    input: &PeriodicCostInput,
) -> Result<PeriodicCostResult, ApiError> {
    let available_qty = input.opening_qty + input.receipt_qty - input.return_qty;
    let available_value = input.opening_value + input.receipt_value - input.return_value;
    if available_qty < Decimal::ZERO || input.issue_qty > available_qty {
        return Err(ApiError::UnprocessableEntity(
            "INSUFFICIENT_STOCK".to_string(),
        ));
    }
    let ending_qty = available_qty - input.issue_qty;

    let (weighted_avg_cost, revalued_issue_value, ending_value) = if available_qty == Decimal::ZERO
    {
        if ending_qty > Decimal::ZERO {
            // Prior-period sales return (RETURN_IN) with zero current-period receipts/opening:
            // preserve restocked inventory value at original issue cost so delta_cogs = 0.
            let restock_val = -input.provisional_issue_value;
            let avg = (restock_val / ending_qty).round_dp(4);
            (avg, input.provisional_issue_value, restock_val)
        } else {
            (Decimal::ZERO, Decimal::ZERO, Decimal::ZERO)
        }
    } else {
        let avg = (available_value / available_qty).round_dp(4);
        if ending_qty == Decimal::ZERO {
            // Exact conservation: zero ending stock must carry zero ending value.
            (avg, available_value, Decimal::ZERO)
        } else if input.issue_qty == Decimal::ZERO {
            (avg, Decimal::ZERO, available_value)
        } else {
            let revalued = (avg * input.issue_qty).round_dp(4);
            let ending = available_value - revalued;
            (avg, revalued, ending)
        }
    };

    let delta_cogs = revalued_issue_value
        - (input.provisional_issue_value + input.return_variance_632)
        - input.prior_adjustment_delta;

    Ok(PeriodicCostResult {
        item_id: input.item_id,
        sku: input.sku.clone(),
        gl_inventory_account: input.gl_inventory_account.clone(),
        opening_qty: input.opening_qty,
        opening_value: input.opening_value,
        receipt_qty: input.receipt_qty,
        receipt_value: input.receipt_value,
        return_qty: input.return_qty,
        return_value: input.return_value,
        issue_qty: input.issue_qty,
        provisional_issue_value: input.provisional_issue_value,
        revalued_issue_value,
        prior_adjustment_delta: input.prior_adjustment_delta,
        delta_cogs,
        weighted_avg_cost,
        ending_qty,
        ending_value,
    })
}

/// Allocates company-wide item ending value across warehouses proportionally by `qty_on_hand`,
/// preserving exact sum (`sum == ending_value`) without rounding leakage.
pub fn allocate_warehouse_values(
    ending_qty: Decimal,
    ending_value: Decimal,
    warehouses: &[(i64, Decimal)],
) -> Vec<(i64, Decimal)> {
    let non_zero_indices: Vec<usize> = warehouses
        .iter()
        .enumerate()
        .filter_map(|(idx, (_, qty))| (*qty > Decimal::ZERO).then_some(idx))
        .collect();

    let mut result: Vec<(i64, Decimal)> = warehouses
        .iter()
        .map(|(wh_id, _)| (*wh_id, Decimal::ZERO))
        .collect();

    if ending_qty <= Decimal::ZERO || non_zero_indices.is_empty() {
        return result;
    }

    let mut allocated = Decimal::ZERO;
    let last_pos = non_zero_indices.len() - 1;
    for (pos, &idx) in non_zero_indices.iter().enumerate() {
        let val = if pos == last_pos {
            ending_value - allocated
        } else {
            let v = (ending_value * warehouses[idx].1 / ending_qty).round_dp(4);
            allocated += v;
            v
        };
        result[idx].1 = val;
    }
    result
}

/// Computes a deterministic 128-bit FNV-1a hex digest of costing inputs for idempotency checks.
pub(crate) fn compute_recalc_input_hash(period_code: &str, inputs: &[PeriodicCostInput]) -> String {
    let mut h1: u64 = 0xcbf29ce484222325;
    let mut h2: u64 = 0x84222325cbf29ce4;
    let mut feed = |bytes: &[u8]| {
        for &b in bytes {
            h1 ^= u64::from(b);
            h1 = h1.wrapping_mul(0x100000001b3);
            h2 = h2.wrapping_mul(0x100000001b3);
            h2 ^= u64::from(b);
        }
        h1 ^= 0xff;
        h1 = h1.wrapping_mul(0x100000001b3);
    };

    feed(period_code.as_bytes());
    for item in inputs {
        feed(&item.item_id.to_le_bytes());
        feed(item.gl_inventory_account.as_bytes());
        feed(item.opening_qty.normalize().to_string().as_bytes());
        feed(item.opening_value.normalize().to_string().as_bytes());
        feed(item.receipt_qty.normalize().to_string().as_bytes());
        feed(item.receipt_value.normalize().to_string().as_bytes());
        feed(item.return_qty.normalize().to_string().as_bytes());
        feed(item.return_value.normalize().to_string().as_bytes());
        feed(item.issue_qty.normalize().to_string().as_bytes());
        feed(
            item.provisional_issue_value
                .normalize()
                .to_string()
                .as_bytes(),
        );
        feed(item.return_variance_632.normalize().to_string().as_bytes());
    }
    format!("{h1:016x}{h2:016x}")
}

/// Request payload for company-wide periodic weighted-average cost recalculation (D-01.1..D-01.4).
#[derive(Debug, Deserialize)]
pub struct RecalculateCostRequest {
    /// A date within the open accounting period to recalculate.
    pub posting_date: NaiveDate,
}

/// Computes company-wide per-item periodic weighted-average cost for an open period,
/// revalues period issues, posts traceable `ADJUSTMENT` COGS/Inventory GL vouchers,
/// updates `inventory_balances`, and writes an immutable audit trail.
#[post("/api/v1/trading/recalculate-cost")]
pub async fn recalculate_period_cost(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<RecalculateCostRequest>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    // 1. Lock the accounting period row FOR UPDATE (blocks closed periods & serializes concurrent posting/closing).
    let period_code = ensure_open_period(&mut tx, &client.company_id, body.posting_date).await?;
    let (start_date, end_date) = sqlx::query_as::<_, (NaiveDate, NaiveDate)>(
        "SELECT start_date, end_date FROM accounting_periods
         WHERE company_id = $1 AND period_code = $2",
    )
    .bind(&client.company_id)
    .bind(&period_code)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    // Guard against corrupting current-state inventory_balances when later-period activity exists.
    let has_later_activity: bool = sqlx::query_scalar(
        "SELECT EXISTS(
             SELECT 1
             FROM inventory_movements m
             LEFT JOIN vouchers v
               ON v.id = m.voucher_id AND v.company_id = m.company_id
             WHERE m.company_id = $1
               AND m.movement_date > $2
               AND (m.voucher_id IS NULL OR v.status IN ('POSTED', 'REVERSED'))
         ) OR EXISTS(
             SELECT 1
             FROM inventory_cost_recalculations r
             JOIN accounting_periods ap
               ON ap.company_id = r.company_id AND ap.period_code = r.period_code
             WHERE r.company_id = $1
               AND ap.start_date > $2
         )",
    )
    .bind(&client.company_id)
    .bind(end_date)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if has_later_activity {
        return Err(ApiError::UnprocessableEntity(
            "LATER_PERIOD_ACTIVITY_EXISTS: cannot recalculate an earlier period while later-period inventory movements or costing runs exist".to_string(),
        ));
    }

    // 2. Lock all inventory_balances rows for this company in deterministic order.
    let balance_rows = sqlx::query_as::<_, (i64, i64, Decimal)>(
        "SELECT item_id, warehouse_id, qty_on_hand
         FROM inventory_balances
         WHERE company_id = $1
         ORDER BY item_id, warehouse_id
         FOR UPDATE",
    )
    .bind(&client.company_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    // 3. Load all items and aggregate opening, period movements, return 632 variances, and prior adjustments.
    let inputs = load_periodic_cost_inputs(
        &mut tx,
        &client.company_id,
        start_date,
        end_date,
        &period_code,
    )
    .await?;

    let input_hash = compute_recalc_input_hash(&period_code, &inputs);

    // 4. Idempotency check: if latest run in this period has identical input_hash, replay without posting.
    if let Some((latest_run_id, latest_run_no, latest_voucher_id, latest_total_delta, latest_hash)) =
        sqlx::query_as::<_, (i64, i32, Option<i64>, Decimal, String)>(
            "SELECT id, run_no, voucher_id, total_cogs_delta, input_hash
             FROM inventory_cost_recalculations
             WHERE company_id = $1 AND period_code = $2
             ORDER BY run_no DESC
             LIMIT 1",
        )
        .bind(&client.company_id)
        .bind(&period_code)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
        && latest_hash == input_hash
    {
        let mut results: Vec<PeriodicCostResult> = inputs
            .iter()
            .map(compute_periodic_item_cost)
            .collect::<Result<Vec<_>, _>>()?;
        let saved_deltas: BTreeMap<i64, Decimal> = sqlx::query_as::<_, (i64, Decimal)>(
            "SELECT item_id, delta_cogs FROM inventory_cost_recalculation_items WHERE recalculation_id = $1",
        )
        .bind(latest_run_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .into_iter()
        .collect();
        for r in &mut results {
            if let Some(&d) = saved_deltas.get(&r.item_id) {
                r.delta_cogs = d;
            }
        }
        tx.commit()
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        return Ok(HttpResponse::Ok().json(build_recalc_response(
            &period_code,
            latest_run_no,
            latest_voucher_id,
            latest_total_delta,
            true,
            &results,
        )));
    }

    // 5. Compute periodic weighted-average cost & delta COGS for every item.
    let results: Vec<PeriodicCostResult> = inputs
        .iter()
        .map(compute_periodic_item_cost)
        .collect::<Result<Vec<_>, _>>()?;

    let next_run_no: i32 = sqlx::query_scalar::<_, i32>(
        "SELECT COALESCE(MAX(run_no), 0) + 1
         FROM inventory_cost_recalculations
         WHERE company_id = $1 AND period_code = $2",
    )
    .bind(&client.company_id)
    .bind(&period_code)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    // 6. Aggregate GL adjustment lines per inventory control account.
    let mut delta_by_account: BTreeMap<String, Decimal> = BTreeMap::new();
    let mut total_cogs_delta = Decimal::ZERO;
    for r in &results {
        total_cogs_delta += r.delta_cogs;
        if r.delta_cogs != Decimal::ZERO {
            *delta_by_account
                .entry(r.gl_inventory_account.clone())
                .or_insert(Decimal::ZERO) += r.delta_cogs;
        }
    }

    let mut voucher_lines: Vec<VoucherLineInput> = Vec::new();
    for (inv_acc, net_delta) in delta_by_account {
        if net_delta > Decimal::ZERO {
            voucher_lines.push(VoucherLineInput {
                account_code: "632".to_string(),
                debit: net_delta,
                credit: Decimal::ZERO,
            });
            voucher_lines.push(VoucherLineInput {
                account_code: inv_acc,
                debit: Decimal::ZERO,
                credit: net_delta,
            });
        } else if net_delta < Decimal::ZERO {
            let abs_delta = -net_delta;
            voucher_lines.push(VoucherLineInput {
                account_code: inv_acc,
                debit: abs_delta,
                credit: Decimal::ZERO,
            });
            voucher_lines.push(VoucherLineInput {
                account_code: "632".to_string(),
                debit: Decimal::ZERO,
                credit: abs_delta,
            });
        }
    }

    let voucher_id = if !voucher_lines.is_empty() {
        let posting_date = end_date.min(body.posting_date);
        let desc = format!(
            "Month-end weighted-average COGS adjustment ({period_code} run #{next_run_no})"
        );
        let idem_key = format!("recalc-cogs-{period_code}-run-{next_run_no}");
        let (voucher, _) = post_voucher_with_correction_in_tx(
            &client.pool,
            &mut tx,
            &client.company_id,
            user.user_id,
            posting_date,
            &desc,
            &idem_key,
            &voucher_lines,
            Some("ADJUSTMENT"),
        )
        .await?;
        Some(voucher.id)
    } else {
        None
    };

    // 7. Update inventory_balances across warehouses so sum(warehouse total_value) == item ending_value.
    let mut wh_by_item: BTreeMap<i64, Vec<(i64, Decimal)>> = BTreeMap::new();
    for (item_id, wh_id, qty) in balance_rows {
        wh_by_item.entry(item_id).or_default().push((wh_id, qty));
    }

    for r in &results {
        if let Some(whs) = wh_by_item.get(&r.item_id) {
            let allocated = allocate_warehouse_values(r.ending_qty, r.ending_value, whs);
            for (wh_id, wh_val) in allocated {
                sqlx::query(
                    "UPDATE inventory_balances SET total_value = $1
                     WHERE company_id = $2 AND warehouse_id = $3 AND item_id = $4",
                )
                .bind(wh_val)
                .bind(&client.company_id)
                .bind(wh_id)
                .bind(r.item_id)
                .execute(&mut *tx)
                .await
                .map_err(|e| ApiError::Internal(e.to_string()))?;
            }
        }
    }

    // 8. Persist recalculation run header, per-item snapshot, and audit log.
    let recalc_id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO inventory_cost_recalculations
            (company_id, period_code, run_no, voucher_id, total_cogs_delta, input_hash, actor_user_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING id",
    )
    .bind(&client.company_id)
    .bind(&period_code)
    .bind(next_run_no)
    .bind(voucher_id)
    .bind(total_cogs_delta)
    .bind(&input_hash)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    for r in &results {
        sqlx::query(
            "INSERT INTO inventory_cost_recalculation_items
                (recalculation_id, company_id, period_code, item_id,
                 opening_qty, opening_value, receipt_qty, receipt_value,
                 return_qty, return_value, issue_qty, provisional_issue_value,
                 revalued_issue_value, prior_adjustment_delta, delta_cogs,
                 weighted_avg_cost, ending_qty, ending_value)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)",
        )
        .bind(recalc_id)
        .bind(&client.company_id)
        .bind(&period_code)
        .bind(r.item_id)
        .bind(r.opening_qty)
        .bind(r.opening_value)
        .bind(r.receipt_qty)
        .bind(r.receipt_value)
        .bind(r.return_qty)
        .bind(r.return_value)
        .bind(r.issue_qty)
        .bind(r.provisional_issue_value)
        .bind(r.revalued_issue_value)
        .bind(r.prior_adjustment_delta)
        .bind(r.delta_cogs)
        .bind(r.weighted_avg_cost)
        .bind(r.ending_qty)
        .bind(r.ending_value)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id)
         VALUES ($1, $2, 'RECALCULATE_COST', 'inventory_cost_recalculation', $3)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(format!("{period_code}#run-{next_run_no}"))
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(build_recalc_response(
        &period_code,
        next_run_no,
        voucher_id,
        total_cogs_delta,
        false,
        &results,
    )))
}

/// Loads per-item periodic costing inputs for `[start_date, end_date]` without mutating state.
pub(crate) async fn load_periodic_cost_inputs(
    conn: &mut sqlx::PgConnection,
    company_id: &str,
    start_date: NaiveDate,
    end_date: NaiveDate,
    period_code: &str,
) -> Result<Vec<PeriodicCostInput>, ApiError> {
    let item_rows = sqlx::query_as::<
        _,
        (
            i64,
            String,
            String,
            Decimal,
            Decimal,
            Decimal,
            Decimal,
            Decimal,
            Decimal,
            Decimal,
            Decimal,
            Decimal,
            Decimal,
        ),
    >(
        "WITH valid_movements AS (
             SELECT m.item_id, m.movement_type, m.movement_date, m.qty, m.total_cost, m.voucher_id
             FROM inventory_movements m
             LEFT JOIN vouchers v
               ON v.id = m.voucher_id AND v.company_id = m.company_id
             WHERE m.company_id = $1
               AND (
                   m.voucher_id IS NULL
                   OR (v.status = 'POSTED' AND v.correction_type IS DISTINCT FROM 'FULL_REVERSAL')
               )
         ),
         return_632_var AS (
             SELECT m.item_id,
                    COALESCE(SUM(CASE WHEN m.movement_date < $2 THEN (l.debit - l.credit) ELSE 0 END), 0) AS prior_var,
                    COALESCE(SUM(CASE WHEN m.movement_date BETWEEN $2 AND $3 THEN (l.debit - l.credit) ELSE 0 END), 0) AS period_var
             FROM valid_movements m
             JOIN voucher_lines l
               ON l.company_id = $1 AND l.voucher_id = m.voucher_id AND l.account_code = '632'
             WHERE m.movement_type = 'RETURN_OUT' AND m.voucher_id IS NOT NULL
             GROUP BY m.item_id
         ),
         prior_period_adj AS (
             SELECT ri.item_id, COALESCE(SUM(ri.delta_cogs), 0) AS adj_delta
             FROM inventory_cost_recalculation_items ri
             JOIN accounting_periods ap
               ON ap.company_id = ri.company_id AND ap.period_code = ri.period_code
             WHERE ri.company_id = $1
               AND ap.end_date < $2
             GROUP BY ri.item_id
         ),
         current_period_adj AS (
             SELECT ri.item_id, COALESCE(SUM(ri.delta_cogs), 0) AS adj_delta
             FROM inventory_cost_recalculation_items ri
             WHERE ri.company_id = $1
               AND ri.period_code = $4
             GROUP BY ri.item_id
         )
         SELECT i.id,
                i.sku,
                i.gl_inventory_account,
                COALESCE(SUM(CASE WHEN vm.movement_date < $2 OR (vm.movement_date BETWEEN $2 AND $3 AND vm.movement_type = 'OPENING') THEN
                    CASE
                        WHEN vm.movement_type IN ('OPENING', 'RECEIPT', 'TRANSFER_IN', 'RETURN_IN') THEN vm.qty
                        WHEN vm.movement_type IN ('ISSUE', 'RETURN_OUT', 'TRANSFER_OUT') THEN -vm.qty
                        ELSE 0
                    END
                ELSE 0 END), 0) AS opening_qty,
                COALESCE(SUM(CASE WHEN vm.movement_date < $2 OR (vm.movement_date BETWEEN $2 AND $3 AND vm.movement_type = 'OPENING') THEN
                    CASE
                        WHEN vm.movement_type IN ('OPENING', 'RECEIPT', 'RETURN_IN') THEN vm.total_cost
                        WHEN vm.movement_type IN ('ISSUE', 'RETURN_OUT') THEN -vm.total_cost
                        ELSE 0
                    END
                ELSE 0 END), 0) - COALESCE(MAX(ppa.adj_delta), 0) - COALESCE(MAX(rv.prior_var), 0) AS opening_value,
                COALESCE(SUM(CASE WHEN vm.movement_date BETWEEN $2 AND $3 AND vm.movement_type = 'RECEIPT' THEN vm.qty ELSE 0 END), 0) AS receipt_qty,
                COALESCE(SUM(CASE WHEN vm.movement_date BETWEEN $2 AND $3 AND vm.movement_type = 'RECEIPT' THEN vm.total_cost ELSE 0 END), 0) AS receipt_value,
                COALESCE(SUM(CASE WHEN vm.movement_date BETWEEN $2 AND $3 AND vm.movement_type = 'RETURN_OUT' THEN vm.qty ELSE 0 END), 0) AS return_qty,
                COALESCE(SUM(CASE WHEN vm.movement_date BETWEEN $2 AND $3 AND vm.movement_type = 'RETURN_OUT' THEN vm.total_cost ELSE 0 END), 0) AS return_value,
                COALESCE(SUM(CASE WHEN vm.movement_date BETWEEN $2 AND $3 THEN
                    CASE
                        WHEN vm.movement_type = 'ISSUE' THEN vm.qty
                        WHEN vm.movement_type = 'RETURN_IN' THEN -vm.qty
                        ELSE 0
                    END
                ELSE 0 END), 0) AS issue_qty,
                COALESCE(SUM(CASE WHEN vm.movement_date BETWEEN $2 AND $3 THEN
                    CASE
                        WHEN vm.movement_type = 'ISSUE' THEN vm.total_cost
                        WHEN vm.movement_type = 'RETURN_IN' THEN -vm.total_cost
                        ELSE 0
                    END
                ELSE 0 END), 0) AS provisional_issue_value,
                COALESCE(MAX(rv.period_var), 0) AS return_variance_632,
                COALESCE(MAX(cpa.adj_delta), 0) AS prior_adjustment_delta
         FROM items i
         LEFT JOIN valid_movements vm ON vm.item_id = i.id
         LEFT JOIN return_632_var rv ON rv.item_id = i.id
         LEFT JOIN prior_period_adj ppa ON ppa.item_id = i.id
         LEFT JOIN current_period_adj cpa ON cpa.item_id = i.id
         WHERE i.company_id = $1
         GROUP BY i.id, i.sku, i.gl_inventory_account
         ORDER BY i.sku",
    )
    .bind(company_id)
    .bind(start_date)
    .bind(end_date)
    .bind(period_code)
    .fetch_all(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(item_rows
        .into_iter()
        .map(
            |(
                item_id,
                sku,
                gl_inventory_account,
                opening_qty,
                opening_value,
                receipt_qty,
                receipt_value,
                return_qty,
                return_value,
                issue_qty,
                provisional_issue_value,
                return_variance_632,
                prior_adjustment_delta,
            )| PeriodicCostInput {
                item_id,
                sku,
                gl_inventory_account,
                opening_qty,
                opening_value,
                receipt_qty,
                receipt_value,
                return_qty,
                return_value,
                issue_qty,
                provisional_issue_value,
                return_variance_632,
                prior_adjustment_delta,
            },
        )
        .collect())
}

fn build_recalc_response(
    period_code: &str,
    run_no: i32,
    voucher_id: Option<i64>,
    total_cogs_delta: Decimal,
    replayed: bool,
    results: &[PeriodicCostResult],
) -> serde_json::Value {
    let items: Vec<serde_json::Value> = results
        .iter()
        .map(|r| {
            serde_json::json!({
                "item_id": r.item_id,
                "sku": r.sku,
                "opening_qty": r.opening_qty,
                "opening_value": r.opening_value,
                "receipt_qty": r.receipt_qty,
                "receipt_value": r.receipt_value,
                "return_qty": r.return_qty,
                "return_value": r.return_value,
                "issue_qty": r.issue_qty,
                "provisional_issue_value": r.provisional_issue_value,
                "revalued_issue_value": r.revalued_issue_value,
                "delta_cogs": r.delta_cogs,
                "total_qty": r.ending_qty,
                "total_value": r.ending_value,
                "avg_unit_cost": r.weighted_avg_cost,
                "ending_qty": r.ending_qty,
                "ending_value": r.ending_value,
                "weighted_avg_cost": r.weighted_avg_cost
            })
        })
        .collect();

    serde_json::json!({
        "period_code": period_code,
        "run_no": run_no,
        "voucher_id": voucher_id,
        "total_cogs_delta": total_cogs_delta,
        "replayed": replayed,
        "items": items
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periodic_cost_revalues_issue_and_tracks_delta() {
        let input = PeriodicCostInput {
            item_id: 1,
            sku: "SKU-1".to_string(),
            gl_inventory_account: "156".to_string(),
            opening_qty: Decimal::new(100, 0),
            opening_value: Decimal::new(1_000_000, 0),
            receipt_qty: Decimal::new(100, 0),
            receipt_value: Decimal::new(1_200_000, 0),
            return_qty: Decimal::ZERO,
            return_value: Decimal::ZERO,
            issue_qty: Decimal::new(50, 0),
            provisional_issue_value: Decimal::new(500_000, 0),
            return_variance_632: Decimal::ZERO,
            prior_adjustment_delta: Decimal::ZERO,
        };
        let res = compute_periodic_item_cost(&input).unwrap();
        assert_eq!(res.weighted_avg_cost, Decimal::new(11_000, 0));
        assert_eq!(res.revalued_issue_value, Decimal::new(550_000, 0));
        assert_eq!(res.delta_cogs, Decimal::new(50_000, 0));
        assert_eq!(res.ending_qty, Decimal::new(150, 0));
        assert_eq!(res.ending_value, Decimal::new(1_650_000, 0));
    }

    #[test]
    fn periodic_cost_zero_ending_stock_absorbs_rounding_residual() {
        let input = PeriodicCostInput {
            item_id: 1,
            sku: "SKU-R".to_string(),
            gl_inventory_account: "156".to_string(),
            opening_qty: Decimal::ZERO,
            opening_value: Decimal::ZERO,
            receipt_qty: Decimal::new(3, 0),
            receipt_value: Decimal::new(100, 0),
            return_qty: Decimal::ZERO,
            return_value: Decimal::ZERO,
            issue_qty: Decimal::new(3, 0),
            provisional_issue_value: Decimal::new(999_900, 4),
            return_variance_632: Decimal::ZERO,
            prior_adjustment_delta: Decimal::ZERO,
        };
        let res = compute_periodic_item_cost(&input).unwrap();
        assert_eq!(res.ending_qty, Decimal::ZERO);
        assert_eq!(res.ending_value, Decimal::ZERO);
        assert_eq!(res.revalued_issue_value, Decimal::new(100, 0));
    }

    #[test]
    fn periodic_cost_accounts_for_return_632_variance_without_double_booking() {
        // Purchase 1: 10 @ 10,000 = 100,000; Purchase 2: 10 @ 14,000 = 140,000
        // Sale: 10 @ provisional 12,000 = 120,000; Return 10 @ 14,000 (inv_credit=120,000, Cr 632 20,000 => return_variance_632 = -20,000)
        let input = PeriodicCostInput {
            item_id: 1,
            sku: "SKU-VAR".to_string(),
            gl_inventory_account: "156".to_string(),
            opening_qty: Decimal::ZERO,
            opening_value: Decimal::ZERO,
            receipt_qty: Decimal::new(20, 0),
            receipt_value: Decimal::new(240_000, 0),
            return_qty: Decimal::new(10, 0),
            return_value: Decimal::new(140_000, 0),
            issue_qty: Decimal::new(10, 0),
            provisional_issue_value: Decimal::new(120_000, 0),
            return_variance_632: Decimal::new(-20_000, 0),
            prior_adjustment_delta: Decimal::ZERO,
        };
        let res = compute_periodic_item_cost(&input).unwrap();
        assert_eq!(res.revalued_issue_value, Decimal::new(100_000, 0));
        assert_eq!(res.delta_cogs, Decimal::ZERO);
        assert_eq!(res.ending_qty, Decimal::ZERO);
        assert_eq!(res.ending_value, Decimal::ZERO);
    }

    #[test]
    fn allocate_warehouse_values_preserves_exact_total() {
        let alloc = allocate_warehouse_values(
            Decimal::new(3, 0),
            Decimal::new(100, 0),
            &[
                (10, Decimal::new(1, 0)),
                (20, Decimal::new(1, 0)),
                (30, Decimal::new(1, 0)),
            ],
        );
        let sum: Decimal = alloc.iter().map(|(_, v)| *v).sum();
        assert_eq!(sum, Decimal::new(100, 0));
        assert_eq!(alloc[0].1, Decimal::new(333_333, 4));
        assert_eq!(alloc[1].1, Decimal::new(333_333, 4));
        assert_eq!(alloc[2].1, Decimal::new(333_334, 4));
    }

    #[test]
    fn periodic_cost_return_in_with_zero_available_preserves_restock_value() {
        let input = PeriodicCostInput {
            item_id: 1,
            sku: "SKU-RETIN".to_string(),
            gl_inventory_account: "156".to_string(),
            opening_qty: Decimal::ZERO,
            opening_value: Decimal::ZERO,
            receipt_qty: Decimal::ZERO,
            receipt_value: Decimal::ZERO,
            return_qty: Decimal::ZERO,
            return_value: Decimal::ZERO,
            issue_qty: Decimal::new(-4, 0),
            provisional_issue_value: Decimal::new(-40_000, 0),
            return_variance_632: Decimal::ZERO,
            prior_adjustment_delta: Decimal::ZERO,
        };
        let res = compute_periodic_item_cost(&input).unwrap();
        assert_eq!(res.ending_qty, Decimal::new(4, 0));
        assert_eq!(res.ending_value, Decimal::new(40_000, 0));
        assert_eq!(res.weighted_avg_cost, Decimal::new(10_000, 0));
        assert_eq!(res.delta_cogs, Decimal::ZERO);
    }
}
