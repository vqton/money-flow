//! Chart of Accounts API handlers (`GET`, `POST`, `PATCH`, `DELETE`, and regime-aware `/seed`).

pub use crate::accounting_core::coa_seed::seed_accounts;
use crate::{
    accounting_core::{context::ActiveClient, foundation::validate_normal_balance},
    config::AppConfig,
    error::ApiError,
    firm::auth::{AuthenticatedUser, require_chief_or_admin},
};
use actix_web::{HttpResponse, delete, get, patch, post, web};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Chart of Accounts entry DTO with hierarchy and control flags.
#[derive(Debug, Serialize)]
pub struct AccountDto {
    /// Account code (e.g. `1111`).
    pub account_code: String,
    /// Vietnamese statutory name.
    pub name_vi: String,
    /// English name.
    pub name_en: String,
    /// `DEBIT`, `CREDIT`, or `BOTH`.
    pub normal_balance: String,
    /// Parent account code (`None` for Level-1 accounts).
    pub parent_code: Option<String>,
    /// Hierarchy level (`1..=4`).
    pub account_level: i16,
    /// `TRUE` when leaf account (eligible for voucher posting).
    pub is_detail: bool,
    /// `TRUE` for partner/debt control accounts (`131*`, `331*`, etc.).
    pub is_debt_account: bool,
    /// `TRUE` for foreign-currency tracked accounts.
    pub is_fx_tracked: bool,
    /// `TRUE` for statutory system-seeded accounts.
    pub is_system: bool,
    /// Active flag.
    pub is_active: bool,
}

type AccountRow = (
    String,
    String,
    String,
    String,
    Option<String>,
    i16,
    bool,
    bool,
    bool,
    bool,
    bool,
);

fn map_account_row(r: AccountRow) -> AccountDto {
    AccountDto {
        account_code: r.0,
        name_vi: r.1,
        name_en: r.2,
        normal_balance: r.3,
        parent_code: r.4,
        account_level: r.5,
        is_detail: r.6,
        is_debt_account: r.7,
        is_fx_tracked: r.8,
        is_system: r.9,
        is_active: r.10,
    }
}

/// Lists all accounts in the active client's Chart of Accounts.
#[get("/api/v1/accounting/accounts")]
pub async fn list_accounts(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, AccountRow>(
        "SELECT account_code, name_vi, name_en, normal_balance, parent_code, account_level,
                is_detail, is_debt_account, is_fx_tracked, is_system, is_active
         FROM chart_of_accounts WHERE company_id = $1 ORDER BY account_code",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let accounts: Vec<AccountDto> = rows.into_iter().map(map_account_row).collect();
    Ok(HttpResponse::Ok().json(accounts))
}

/// Request payload to create/upsert an account.
#[derive(Debug, Deserialize)]
pub struct UpsertAccountRequest {
    /// Account code.
    pub account_code: String,
    /// Vietnamese account name.
    pub name_vi: String,
    /// Optional English account name.
    #[serde(default)]
    pub name_en: String,
    /// `DEBIT`, `CREDIT`, or `BOTH`.
    pub normal_balance: String,
    /// Optional parent account code.
    #[serde(default)]
    pub parent_code: Option<String>,
    /// Optional debt control flag.
    #[serde(default)]
    pub is_debt_account: bool,
    /// Optional FX tracking flag.
    #[serde(default)]
    pub is_fx_tracked: bool,
}

/// Creates or updates an account in the active client's Chart of Accounts.
#[post("/api/v1/accounting/accounts")]
pub async fn upsert_account(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<UpsertAccountRequest>,
) -> Result<HttpResponse, ApiError> {
    require_chief_or_admin(&user)?;
    let code = body.account_code.trim();
    let name = body.name_vi.trim();
    if code.is_empty() || name.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "account_code and name_vi must not be empty".to_string(),
        ));
    }
    let normal_balance = validate_normal_balance(&body.normal_balance)?;
    let parent_code = body
        .parent_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let existing: Option<(bool, Option<String>, String)> = sqlx::query_as(
        "SELECT is_system, parent_code, normal_balance
         FROM chart_of_accounts WHERE company_id = $1 AND account_code = $2",
    )
    .bind(&client.company_id)
    .bind(code)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let old_parent_code = if let Some((is_sys, ref old_p, ref old_nb)) = existing {
        if is_sys && (*old_p != parent_code || old_nb != normal_balance) {
            return Err(ApiError::UnprocessableEntity(
                "SYSTEM_ACCOUNT_PROTECTED: cannot change parent_code or normal_balance of a statutory account".into(),
            ));
        }
        old_p.clone()
    } else {
        None
    };

    let account_level: i16 = if let Some(ref p) = parent_code {
        if p == code {
            return Err(ApiError::UnprocessableEntity(
                "parent_code cannot equal account_code".to_string(),
            ));
        }
        // Walk ancestors to prevent multi-hop circular parent_code graphs
        let mut cursor = Some(p.clone());
        for _ in 0..8 {
            let Some(curr) = cursor else { break };
            if curr == code {
                return Err(ApiError::UnprocessableEntity(
                    "CIRCULAR_PARENT_ACCOUNT: parent_code creates an ancestor cycle".into(),
                ));
            }
            cursor = sqlx::query_scalar::<_, Option<String>>(
                "SELECT parent_code FROM chart_of_accounts WHERE company_id = $1 AND account_code = $2",
            )
            .bind(&client.company_id)
            .bind(&curr)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?
            .flatten();
        }

        let parent_level: Option<i16> = sqlx::query_scalar(
            "SELECT account_level FROM chart_of_accounts WHERE company_id = $1 AND account_code = $2",
        )
        .bind(&client.company_id)
        .bind(p)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        let Some(pl) = parent_level else {
            return Err(ApiError::UnprocessableEntity(format!(
                "parent account_code `{p}` not found"
            )));
        };

        let parent_in_use: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM voucher_lines WHERE company_id = $1 AND account_code = $2)",
        )
        .bind(&client.company_id)
        .bind(p)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if parent_in_use {
            return Err(ApiError::UnprocessableEntity(format!(
                "PARENT_ACCOUNT_IN_USE: cannot add child under `{p}` which already has posted voucher lines"
            )));
        }

        sqlx::query(
            "UPDATE chart_of_accounts SET is_detail = FALSE WHERE company_id = $1 AND account_code = $2",
        )
        .bind(&client.company_id)
        .bind(p)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        pl + 1
    } else {
        1
    };

    let has_children: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM chart_of_accounts WHERE company_id = $1 AND parent_code = $2)",
    )
    .bind(&client.company_id)
    .bind(code)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    let is_detail = !has_children;

    sqlx::query(
        "INSERT INTO chart_of_accounts
         (account_code, company_id, name_vi, name_en, normal_balance, parent_code, account_level, is_detail, is_debt_account, is_fx_tracked, is_system, is_active)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, FALSE, TRUE)
         ON CONFLICT (account_code) DO UPDATE
         SET name_vi = EXCLUDED.name_vi,
             name_en = EXCLUDED.name_en,
             normal_balance = EXCLUDED.normal_balance,
             parent_code = EXCLUDED.parent_code,
             account_level = EXCLUDED.account_level,
             is_detail = EXCLUDED.is_detail,
             is_debt_account = EXCLUDED.is_debt_account,
             is_fx_tracked = EXCLUDED.is_fx_tracked",
    )
    .bind(code)
    .bind(&client.company_id)
    .bind(name)
    .bind(body.name_en.trim())
    .bind(normal_balance)
    .bind(&parent_code)
    .bind(account_level)
    .bind(is_detail)
    .bind(body.is_debt_account)
    .bind(body.is_fx_tracked)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if let Some(ref old_p) = old_parent_code
        && old_parent_code != parent_code
    {
        let remaining: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM chart_of_accounts WHERE company_id = $1 AND parent_code = $2)",
        )
        .bind(&client.company_id)
        .bind(old_p)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if !remaining {
            sqlx::query(
                "UPDATE chart_of_accounts SET is_detail = TRUE WHERE company_id = $1 AND account_code = $2",
            )
            .bind(&client.company_id)
            .bind(old_p)
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        }
    }

    let row = sqlx::query_as::<_, AccountRow>(
        "SELECT account_code, name_vi, name_en, normal_balance, parent_code, account_level,
                is_detail, is_debt_account, is_fx_tracked, is_system, is_active
         FROM chart_of_accounts WHERE company_id = $1 AND account_code = $2",
    )
    .bind(&client.company_id)
    .bind(code)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(map_account_row(row)))
}

/// Request payload to update mutable fields of an account.
#[derive(Debug, Deserialize)]
pub struct PatchAccountRequest {
    /// Optional Vietnamese name.
    pub name_vi: Option<String>,
    /// Optional English name.
    pub name_en: Option<String>,
    /// Optional debt control flag.
    pub is_debt_account: Option<bool>,
    /// Optional FX tracking flag.
    pub is_fx_tracked: Option<bool>,
    /// Optional active flag (`false` to deactivate).
    pub is_active: Option<bool>,
}

/// Updates account metadata or active state (`CHIEF_ACCOUNTANT` / `ADMIN`).
#[patch("/api/v1/accounting/accounts/{account_code}")]
pub async fn patch_account(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<String>,
    body: web::Json<PatchAccountRequest>,
) -> Result<HttpResponse, ApiError> {
    require_chief_or_admin(&user)?;
    if let Some(ref nv) = body.name_vi
        && nv.trim().is_empty()
    {
        return Err(ApiError::UnprocessableEntity(
            "name_vi must not be empty".to_string(),
        ));
    }
    let code = path.into_inner();
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let updated = sqlx::query_as::<_, AccountRow>(
        "UPDATE chart_of_accounts
         SET name_vi = COALESCE($3, name_vi),
             name_en = COALESCE($4, name_en),
             is_debt_account = COALESCE($5, is_debt_account),
             is_fx_tracked = COALESCE($6, is_fx_tracked),
             is_active = COALESCE($7, is_active)
         WHERE company_id = $1 AND account_code = $2
         RETURNING account_code, name_vi, name_en, normal_balance, parent_code, account_level,
                   is_detail, is_debt_account, is_fx_tracked, is_system, is_active",
    )
    .bind(&client.company_id)
    .bind(code.trim())
    .bind(body.name_vi.as_deref().map(str::trim))
    .bind(body.name_en.as_deref().map(str::trim))
    .bind(body.is_debt_account)
    .bind(body.is_fx_tracked)
    .bind(body.is_active)
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let Some(row) = updated else {
        return Err(ApiError::NotFound(format!("account `{code}` not found")));
    };

    Ok(HttpResponse::Ok().json(map_account_row(row)))
}

/// Deletes a custom unused leaf account; blocks deletion (`422`) of system, parent, or posted accounts.
#[delete("/api/v1/accounting/accounts/{account_code}")]
pub async fn delete_account(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError> {
    require_chief_or_admin(&user)?;
    let code = path.into_inner();
    let code = code.trim();
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let info: Option<(bool, Option<String>)> = sqlx::query_as(
        "SELECT is_system, parent_code FROM chart_of_accounts WHERE company_id = $1 AND account_code = $2",
    )
    .bind(&client.company_id)
    .bind(code)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let Some((is_system, parent_code)) = info else {
        return Err(ApiError::NotFound(format!("account `{code}` not found")));
    };
    if is_system {
        return Err(ApiError::UnprocessableEntity(
            "SYSTEM_ACCOUNT_PROTECTED: statutory accounts cannot be deleted; set is_active = false instead".into(),
        ));
    }

    let has_children: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM chart_of_accounts WHERE company_id = $1 AND parent_code = $2)",
    )
    .bind(&client.company_id)
    .bind(code)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if has_children {
        return Err(ApiError::UnprocessableEntity(
            "ACCOUNT_HAS_CHILDREN: delete or reassign child accounts first".into(),
        ));
    }

    let in_use: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM voucher_lines WHERE company_id = $1 AND account_code = $2)",
    )
    .bind(&client.company_id)
    .bind(code)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if in_use {
        return Err(ApiError::UnprocessableEntity(
            "ACCOUNT_IN_USE: account has posted voucher lines; set is_active = false instead"
                .into(),
        ));
    }

    sqlx::query("DELETE FROM chart_of_accounts WHERE company_id = $1 AND account_code = $2")
        .bind(&client.company_id)
        .bind(code)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    if let Some(p) = parent_code {
        let remaining: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM chart_of_accounts WHERE company_id = $1 AND parent_code = $2)",
        )
        .bind(&client.company_id)
        .bind(&p)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if !remaining {
            sqlx::query(
                "UPDATE chart_of_accounts SET is_detail = TRUE WHERE company_id = $1 AND account_code = $2",
            )
            .bind(&client.company_id)
            .bind(&p)
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        }
    }

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({ "deleted": code })))
}
