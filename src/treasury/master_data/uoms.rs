//! Unit of Measure (Đơn vị tính) master data endpoints and validation.

use crate::{
    accounting_core::context::ActiveClient, config::AppConfig, error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, patch, post, web};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Unit of Measure (Đơn vị tính) DTO.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct UomDto {
    /// Internal ID.
    pub id: i64,
    /// Short UOM code (e.g. `CAI`, `KG`, `HOP`).
    pub code: String,
    /// Vietnamese display name.
    pub name: String,
    /// Active flag.
    pub is_active: bool,
}

/// Request payload to create a Unit of Measure.
#[derive(Debug, Deserialize)]
pub struct CreateUomRequest {
    /// Unique code within the client.
    pub code: String,
    /// Display name.
    pub name: String,
}

/// Request payload to update an existing Unit of Measure (`name` and/or `is_active`).
#[derive(Debug, Deserialize)]
pub struct PatchUomRequest {
    /// Updated Vietnamese display name.
    #[serde(default)]
    pub name: Option<String>,
    /// Active / deactivated flag (`Ngừng sử dụng` = `false`).
    #[serde(default)]
    pub is_active: Option<bool>,
}

/// Validates and normalizes a [`PatchUomRequest`], ensuring at least one field is present and `name` is 1..=120 chars.
pub fn validate_patch_uom(req: &PatchUomRequest) -> Result<Option<String>, ApiError> {
    if req.name.is_none() && req.is_active.is_none() {
        return Err(ApiError::UnprocessableEntity(
            "at least one of name or is_active must be provided".to_string(),
        ));
    }
    match &req.name {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.len() > 120 {
                return Err(ApiError::UnprocessableEntity(
                    "uom name must be 1..=120 characters".to_string(),
                ));
            }
            Ok(Some(trimmed.to_string()))
        }
        None => Ok(None),
    }
}

/// Lists all UOMs for the active client.
#[get("/api/v1/accounting/uoms")]
pub async fn list_uoms(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, UomDto>(
        "SELECT id, code, name, is_active FROM uoms WHERE company_id = $1 ORDER BY code ASC",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(rows))
}

/// Creates a Unit of Measure for the active client.
#[post("/api/v1/accounting/uoms")]
pub async fn create_uom(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreateUomRequest>,
) -> Result<HttpResponse, ApiError> {
    let code = body.code.trim().to_uppercase();
    let name = body.name.trim();
    if code.is_empty() || name.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "uom code and name must not be empty".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let row = sqlx::query_as::<_, UomDto>(
        "INSERT INTO uoms (company_id, code, name)
         VALUES ($1, $2, $3)
         RETURNING id, code, name, is_active",
    )
    .bind(&client.company_id)
    .bind(&code)
    .bind(name)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("uom code '{code}' already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(row))
}

/// Updates an existing Unit of Measure's `name` or `is_active` status atomically with `audit_logs`.
#[patch("/api/v1/accounting/uoms/{id}")]
pub async fn update_uom(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<i64>,
    body: web::Json<PatchUomRequest>,
) -> Result<HttpResponse, ApiError> {
    let clean_name = validate_patch_uom(&body)?;
    let uom_id = path.into_inner();
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let updated = sqlx::query_as::<_, UomDto>(
        "UPDATE uoms
         SET name = COALESCE($3, name),
             is_active = COALESCE($4, is_active)
         WHERE company_id = $1 AND id = $2
         RETURNING id, code, name, is_active",
    )
    .bind(&client.company_id)
    .bind(uom_id)
    .bind(clean_name)
    .bind(body.is_active)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let dto = updated.ok_or_else(|| ApiError::NotFound(format!("uom {uom_id} not found")))?;

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'UPDATE_UOM', 'uoms', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(uom_id.to_string())
    .bind(
        serde_json::json!({
            "code": dto.code,
            "name": dto.name,
            "is_active": dto.is_active,
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(dto))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_patch_uom_rejects_empty_payload_and_blank_name() {
        let empty = PatchUomRequest {
            name: None,
            is_active: None,
        };
        assert!(matches!(
            validate_patch_uom(&empty),
            Err(ApiError::UnprocessableEntity(_))
        ));

        let blank = PatchUomRequest {
            name: Some("   ".to_string()),
            is_active: None,
        };
        assert!(matches!(
            validate_patch_uom(&blank),
            Err(ApiError::UnprocessableEntity(_))
        ));

        let too_long = PatchUomRequest {
            name: Some("a".repeat(121)),
            is_active: None,
        };
        assert!(matches!(
            validate_patch_uom(&too_long),
            Err(ApiError::UnprocessableEntity(_))
        ));
    }

    #[test]
    fn validate_patch_uom_trims_valid_name_and_allows_toggle_only() {
        let renamed = PatchUomRequest {
            name: Some("  Hộp 24 lon  ".to_string()),
            is_active: None,
        };
        assert_eq!(
            validate_patch_uom(&renamed).unwrap(),
            Some("Hộp 24 lon".to_string())
        );

        let toggle = PatchUomRequest {
            name: None,
            is_active: Some(false),
        };
        assert_eq!(validate_patch_uom(&toggle).unwrap(), None);
    }
}
