//! Industry Operational Modules: Construction (projects, WIP costs) and Services (contracts).

use crate::{
    accounting_core::{
        VoucherLineInput, context::ActiveClient, foundation::ensure_open_period,
        vouchers::post_voucher_in_tx,
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Validates construction cost type (`MATERIAL`, `LABOR`, `SUBCONTRACTOR`, `OVERHEAD`).
pub fn validate_cost_type(raw: &str) -> Result<&str, ApiError> {
    match raw {
        "MATERIAL" | "LABOR" | "SUBCONTRACTOR" | "OVERHEAD" => Ok(raw),
        _ => Err(ApiError::UnprocessableEntity(
            "cost_type must be MATERIAL, LABOR, SUBCONTRACTOR, or OVERHEAD".to_string(),
        )),
    }
}

/// Computes WIP margin (`contract_value - total_wip_cost`).
pub fn compute_wip_margin(contract_value: Decimal, total_wip_cost: Decimal) -> Decimal {
    contract_value - total_wip_cost
}

/// Construction project DTO.
#[derive(Debug, Serialize)]
pub struct ProjectDto {
    /// Internal project ID.
    pub id: i64,
    /// Project code.
    pub code: String,
    /// Project name.
    pub name: String,
    /// Contract value.
    pub contract_value: Decimal,
    /// Status (`IN_PROGRESS`, `COMPLETED`).
    pub status: String,
}

/// Request payload to create a construction project.
#[derive(Debug, Deserialize)]
pub struct CreateProjectRequest {
    /// Unique project code.
    pub code: String,
    /// Project name.
    pub name: String,
    /// Contract value (`>= 0`).
    pub contract_value: Decimal,
}

/// Creates a construction project for the active client.
#[post("/api/v1/construction/projects")]
pub async fn create_project(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreateProjectRequest>,
) -> Result<HttpResponse, ApiError> {
    let code = body.code.trim();
    let name = body.name.trim();
    if code.is_empty() || name.is_empty() || body.contract_value < Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "code, name must not be empty and contract_value >= 0".to_string(),
        ));
    }
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO construction_projects (company_id, code, name, contract_value, status)
         VALUES ($1, $2, $3, $4, 'IN_PROGRESS') RETURNING id",
    )
    .bind(&client.company_id)
    .bind(code)
    .bind(name)
    .bind(body.contract_value)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("project {code} already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(ProjectDto {
        id,
        code: code.to_string(),
        name: name.to_string(),
        contract_value: body.contract_value,
        status: "IN_PROGRESS".to_string(),
    }))
}

/// Lists construction projects for the active client.
#[get("/api/v1/construction/projects")]
pub async fn list_projects(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, String, Decimal, String)>(
        "SELECT id, code, name, contract_value, status
         FROM construction_projects WHERE company_id = $1 ORDER BY code",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let items: Vec<ProjectDto> = rows
        .into_iter()
        .map(|(id, code, name, contract_value, status)| ProjectDto {
            id,
            code,
            name,
            contract_value,
            status,
        })
        .collect();
    Ok(HttpResponse::Ok().json(items))
}

/// Request payload to record a construction project cost.
#[derive(Debug, Deserialize)]
pub struct RecordProjectCostRequest {
    /// `MATERIAL`, `LABOR`, `SUBCONTRACTOR`, or `OVERHEAD`.
    pub cost_type: String,
    /// Cost amount (`> 0`).
    pub amount: Decimal,
    /// Cost date.
    pub cost_date: NaiveDate,
    /// Optional counterpart GL account (defaults to `331`).
    pub counterpart_account_code: Option<String>,
}

/// Records a WIP cost against a construction project.
#[post("/api/v1/construction/projects/{id}/costs")]
pub async fn record_project_cost(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<i64>,
    body: web::Json<RecordProjectCostRequest>,
) -> Result<HttpResponse, ApiError> {
    let project_id = path.into_inner();
    let cost_type = validate_cost_type(&body.cost_type)?;
    if body.amount <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "amount must be > 0".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    ensure_open_period(&mut tx, &client.company_id, body.cost_date).await?;

    let exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM construction_projects WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if exists == 0 {
        return Err(ApiError::NotFound(format!(
            "project {project_id} not found"
        )));
    }

    // Ensure 154 exists idempotently for clients seeded before Wave 10.13.
    sqlx::query(
        "INSERT INTO chart_of_accounts (company_id, account_code, name_vi, normal_balance, is_active)
         VALUES ($1, '154', 'Chi phí sản xuất, kinh doanh dở dang', 'DEBIT', TRUE) ON CONFLICT DO NOTHING",
    )
    .bind(&client.company_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let counterpart = body
        .counterpart_account_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("3388");
    let lines = vec![
        VoucherLineInput {
            account_code: "154".to_string(),
            debit: body.amount,
            credit: Decimal::ZERO,
        },
        VoucherLineInput {
            account_code: counterpart.to_string(),
            debit: Decimal::ZERO,
            credit: body.amount,
        },
    ];
    let idem_key = format!("prj-cost-{}-{}", project_id, uuid::Uuid::new_v4());
    let desc = format!("Chi phí dở dang công trình #{project_id} ({cost_type})");
    let posted = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        body.cost_date,
        &desc,
        &idem_key,
        &lines,
    )
    .await?;

    let id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO project_costs (company_id, project_id, cost_type, amount, cost_date, voucher_id)
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(&client.company_id)
    .bind(project_id)
    .bind(cost_type)
    .bind(body.amount)
    .bind(body.cost_date)
    .bind(posted.0.id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "id": id,
        "project_id": project_id,
        "cost_type": cost_type,
        "amount": body.amount
    })))
}

/// Returns WIP cost summary for a construction project.
#[get("/api/v1/construction/projects/{id}/wip-summary")]
pub async fn project_wip_summary(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<i64>,
) -> Result<HttpResponse, ApiError> {
    let project_id = path.into_inner();
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let contract_value = sqlx::query_scalar::<_, Decimal>(
        "SELECT contract_value FROM construction_projects WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(project_id)
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("project {project_id} not found")))?;

    let total_wip_cost = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(amount), 0) FROM project_costs WHERE company_id = $1 AND project_id = $2",
    )
    .bind(&client.company_id)
    .bind(project_id)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "project_id": project_id,
        "contract_value": contract_value,
        "total_wip_cost": total_wip_cost,
        "estimated_margin": compute_wip_margin(contract_value, total_wip_cost)
    })))
}

/// Service contract DTO.
#[derive(Debug, Serialize)]
pub struct ServiceContractDto {
    /// Internal contract ID.
    pub id: i64,
    /// Contract code.
    pub code: String,
    /// Customer ID.
    pub customer_id: i64,
    /// Contract title.
    pub title: String,
    /// Contract value.
    pub contract_value: Decimal,
    /// Status.
    pub status: String,
}

/// Request payload to create a service contract.
#[derive(Debug, Deserialize)]
pub struct CreateServiceContractRequest {
    /// Unique contract code.
    pub code: String,
    /// Customer ID.
    pub customer_id: i64,
    /// Contract title.
    pub title: String,
    /// Contract value (`>= 0`).
    pub contract_value: Decimal,
}

/// Creates a service contract for the active client.
#[post("/api/v1/services/contracts")]
pub async fn create_service_contract(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreateServiceContractRequest>,
) -> Result<HttpResponse, ApiError> {
    let code = body.code.trim();
    let title = body.title.trim();
    if code.is_empty() || title.is_empty() || body.contract_value < Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "code, title must not be empty and contract_value >= 0".to_string(),
        ));
    }
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let customer_exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM customers WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(body.customer_id)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if customer_exists == 0 {
        return Err(ApiError::NotFound(format!(
            "customer {} not found",
            body.customer_id
        )));
    }

    let id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO service_contracts (company_id, code, customer_id, title, contract_value, status)
         VALUES ($1, $2, $3, $4, $5, 'ACTIVE') RETURNING id",
    )
    .bind(&client.company_id)
    .bind(code)
    .bind(body.customer_id)
    .bind(title)
    .bind(body.contract_value)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("service contract {code} already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(ServiceContractDto {
        id,
        code: code.to_string(),
        customer_id: body.customer_id,
        title: title.to_string(),
        contract_value: body.contract_value,
        status: "ACTIVE".to_string(),
    }))
}

/// Lists service contracts for the active client.
#[get("/api/v1/services/contracts")]
pub async fn list_service_contracts(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, i64, String, Decimal, String)>(
        "SELECT id, code, customer_id, title, contract_value, status
         FROM service_contracts WHERE company_id = $1 ORDER BY code",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let items: Vec<ServiceContractDto> = rows
        .into_iter()
        .map(
            |(id, code, customer_id, title, contract_value, status)| ServiceContractDto {
                id,
                code,
                customer_id,
                title,
                contract_value,
                status,
            },
        )
        .collect();
    Ok(HttpResponse::Ok().json(items))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cost_type_validation() {
        assert_eq!(validate_cost_type("MATERIAL").unwrap(), "MATERIAL");
        assert_eq!(validate_cost_type("LABOR").unwrap(), "LABOR");
        assert_eq!(
            validate_cost_type("SUBCONTRACTOR").unwrap(),
            "SUBCONTRACTOR"
        );
        assert_eq!(validate_cost_type("OVERHEAD").unwrap(), "OVERHEAD");
        assert!(validate_cost_type("INVALID").is_err());
    }

    #[test]
    fn wip_margin_calculation() {
        assert_eq!(
            compute_wip_margin(Decimal::new(100_000_000, 0), Decimal::new(72_500_000, 0)),
            Decimal::new(27_500_000, 0)
        );
    }
}
