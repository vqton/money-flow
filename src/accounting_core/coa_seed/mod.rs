//! Full Statutory Chart of Accounts Seed (`TT99_2025` Enterprise & `TT133_2016` SME).

mod common_assets;
mod common_liab_eq;
mod regime_specific;

use common_assets::COMMON_ASSET_ACCOUNTS;
use common_liab_eq::COMMON_LIAB_EQ_REV_EXP_ACCOUNTS;
use regime_specific::{TT99_ONLY_ACCOUNTS, TT133_ONLY_ACCOUNTS};

/// Statutory COA seed entry with hierarchy and control metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoaSeedEntry {
    /// Account code (`111`, `1111`, `131`, etc.).
    pub account_code: &'static str,
    /// Vietnamese statutory account name.
    pub name_vi: &'static str,
    /// English account name.
    pub name_en: &'static str,
    /// `DEBIT`, `CREDIT`, or `BOTH`.
    pub normal_balance: &'static str,
    /// Parent account code (`None` for Level-1 accounts).
    pub parent_code: Option<&'static str>,
    /// Hierarchy level (`1..=4`).
    pub account_level: i16,
    /// `TRUE` when leaf account (no children in this regime); `FALSE` for summary parents.
    pub is_detail: bool,
    /// `TRUE` for AR/AP/internal debt accounts (`131*`, `331*`, `136*`, `336*`).
    pub is_debt_account: bool,
    /// `TRUE` for foreign-currency tracked accounts (`1112`, `1122`, etc.).
    pub is_fx_tracked: bool,
}

pub(super) type RawSeedRow = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
    i16,
    bool,
    bool,
);

/// Returns the complete statutory COA entries for `regime_code` (`TT99_2025` or `TT133_2016`),
/// automatically computing `is_detail = true` for leaf accounts with no seeded children.
pub fn full_coa_seed_for_regime(regime_code: &str) -> Vec<CoaSeedEntry> {
    let mut rows: Vec<RawSeedRow> = Vec::with_capacity(115);
    rows.extend_from_slice(COMMON_ASSET_ACCOUNTS);
    rows.extend_from_slice(COMMON_LIAB_EQ_REV_EXP_ACCOUNTS);

    if regime_code.eq_ignore_ascii_case("TT133_2016") {
        rows.extend_from_slice(TT133_ONLY_ACCOUNTS);
    } else {
        if !regime_code.eq_ignore_ascii_case("TT99_2025") {
            tracing::warn!(
                regime_code,
                "unknown accounting regime_code; defaulting COA seed to TT99_2025"
            );
        }
        rows.extend_from_slice(TT99_ONLY_ACCOUNTS);
    }

    rows.iter()
        .map(
            |&(
                account_code,
                name_vi,
                name_en,
                normal_balance,
                parent_code,
                account_level,
                is_debt_account,
                is_fx_tracked,
            )| {
                let has_children = rows
                    .iter()
                    .any(|(_, _, _, _, p, _, _, _)| *p == Some(account_code));
                CoaSeedEntry {
                    account_code,
                    name_vi,
                    name_en,
                    normal_balance,
                    parent_code,
                    account_level,
                    is_detail: !has_children,
                    is_debt_account,
                    is_fx_tracked,
                }
            },
        )
        .collect()
}

/// Idempotently seeds full statutory accounts for the active client's regime (`TT99_2025` or `TT133_2016`),
/// preserving custom sub-accounts and existing `is_active` state.
#[actix_web::post("/api/v1/accounting/accounts/seed")]
pub async fn seed_accounts(
    control_pool: actix_web::web::Data<sqlx::PgPool>,
    cfg: actix_web::web::Data<crate::config::AppConfig>,
    user: crate::firm::auth::AuthenticatedUser,
) -> Result<actix_web::HttpResponse, crate::error::ApiError> {
    crate::firm::auth::require_chief_or_admin(&user)?;
    let client = crate::accounting_core::context::ActiveClient::resolve(
        control_pool.get_ref(),
        cfg.get_ref(),
        &user,
    )
    .await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| crate::error::ApiError::Internal(e.to_string()))?;

    let regime_code: String =
        sqlx::query_scalar("SELECT regime_code FROM company_profile WHERE company_id = $1")
            .bind(&client.company_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| crate::error::ApiError::Internal(e.to_string()))?
            .unwrap_or_else(|| "TT99_2025".to_string());

    let mut seeded_count: u64 = 0;
    for entry in full_coa_seed_for_regime(&regime_code) {
        let res = sqlx::query(
            "INSERT INTO chart_of_accounts
             (account_code, company_id, name_vi, name_en, normal_balance, parent_code, account_level, is_detail, is_debt_account, is_fx_tracked, is_system, is_active)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, TRUE, TRUE)
             ON CONFLICT (account_code) DO UPDATE
             SET name_vi = EXCLUDED.name_vi,
                 name_en = EXCLUDED.name_en,
                 normal_balance = EXCLUDED.normal_balance,
                 parent_code = EXCLUDED.parent_code,
                 account_level = EXCLUDED.account_level,
                 is_detail = CASE
                     WHEN EXISTS (
                         SELECT 1 FROM chart_of_accounts c
                         WHERE c.company_id = EXCLUDED.company_id AND c.parent_code = EXCLUDED.account_code
                     ) THEN FALSE
                     ELSE EXCLUDED.is_detail
                 END,
                 is_debt_account = EXCLUDED.is_debt_account,
                 is_fx_tracked = EXCLUDED.is_fx_tracked,
                 is_system = TRUE",
        )
        .bind(entry.account_code)
        .bind(&client.company_id)
        .bind(entry.name_vi)
        .bind(entry.name_en)
        .bind(entry.normal_balance)
        .bind(entry.parent_code)
        .bind(entry.account_level)
        .bind(entry.is_detail)
        .bind(entry.is_debt_account)
        .bind(entry.is_fx_tracked)
        .execute(&mut *tx)
        .await
        .map_err(|e| crate::error::ApiError::Internal(e.to_string()))?;
        seeded_count += res.rows_affected();
    }

    tx.commit()
        .await
        .map_err(|e| crate::error::ApiError::Internal(e.to_string()))?;

    Ok(actix_web::HttpResponse::Ok().json(serde_json::json!({
        "regime_code": regime_code,
        "seeded": seeded_count
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn tt99_and_tt133_seeds_are_complete_and_valid_trees() {
        let tt99 = full_coa_seed_for_regime("TT99_2025");
        let tt133 = full_coa_seed_for_regime("TT133_2016");

        assert!(tt99.len() >= 100, "TT99 count={}", tt99.len());
        assert!(tt133.len() >= 80, "TT133 count={}", tt133.len());

        assert!(!tt133.iter().any(|e| matches!(
            e.account_code,
            "521" | "621" | "622" | "623" | "627" | "641" | "212" | "213"
        )));
        assert!(tt133.iter().any(|e| e.account_code == "6421"));
        assert!(tt133.iter().any(|e| e.account_code == "6422"));

        for seed in [&tt99, &tt133] {
            let codes: HashSet<&str> = seed.iter().map(|e| e.account_code).collect();
            assert_eq!(codes.len(), seed.len(), "duplicate account_code in seed");
            for entry in seed {
                if let Some(p) = entry.parent_code {
                    assert!(
                        codes.contains(p),
                        "orphan parent_code {p} for {}",
                        entry.account_code
                    );
                    let parent = seed.iter().find(|e| e.account_code == p).unwrap();
                    assert_eq!(entry.account_level, parent.account_level + 1);
                    assert!(!parent.is_detail, "parent {p} must have is_detail=false");
                } else {
                    assert_eq!(entry.account_level, 1);
                }
            }
        }
    }
}
