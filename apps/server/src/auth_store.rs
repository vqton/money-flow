//! `AuthBackend` adapter backed by `RegistryStore` (`SPEC-FND-002`).

use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use api::ApiError;
use api::auth::{AuthBackend, SessionContext};
use app::AppError;
use domain::auth::Role;
use domain::{CompanyId, UserId};
use sha2::{Digest, Sha256};
use store_sqlite::registry::RegistryStore;
use uuid::Uuid;

/// `AuthBackend` implementation persisting users, sessions, and assignments in `registry.db`.
pub struct RegistryAuthBackend {
    registry: Mutex<RegistryStore>,
    session_ttl_secs: u64,
    demo_enabled: bool,
    client_db_dir: Option<std::path::PathBuf>,
}

impl RegistryAuthBackend {
    /// Wraps an opened [`RegistryStore`] with `session_ttl_secs` (`demo_enabled` defaults to `false`).
    #[must_use]
    pub fn new(registry: RegistryStore, session_ttl_secs: u64) -> Self {
        Self {
            registry: Mutex::new(registry),
            session_ttl_secs,
            demo_enabled: false,
            client_db_dir: None,
        }
    }

    /// Sets the client database directory used for backup and health checks.
    #[must_use]
    pub fn with_client_db_dir(mut self, dir: impl Into<std::path::PathBuf>) -> Self {
        self.client_db_dir = Some(dir.into());
        self
    }

    /// Enables or disables 1-click Demo Mode.
    #[must_use]
    pub fn with_demo_enabled(mut self, enabled: bool) -> Self {
        self.demo_enabled = enabled;
        self
    }
}

fn demo_username_for_role(role: Option<&str>) -> Result<&'static str, ApiError> {
    match role.unwrap_or("SystemAdmin").trim() {
        "SystemAdmin" => Ok("demo_admin"),
        "ChiefAccountant" => Ok("demo_accountant"),
        "Auditor" => Ok("demo_viewer"),
        other => Err(ApiError::from(AppError::Validation(format!(
            "unsupported demo role '{other}'"
        )))),
    }
}

fn sha256_hex(raw: &str) -> String {
    let digest = Sha256::digest(raw.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl AuthBackend for RegistryAuthBackend {
    fn login(&self, username: &str, password: &str) -> Result<(String, UserId, String), ApiError> {
        let reg = self.registry.lock().map_err(|_| ApiError::internal())?;
        let user = reg
            .find_user_by_username(username)
            .map_err(|_| ApiError::internal())?
            .ok_or_else(|| ApiError::unauthorized("invalid credentials"))?;
        if !user.is_active || user.password_hash != sha256_hex(password) {
            return Err(ApiError::unauthorized("invalid credentials"));
        }

        let uid = Uuid::parse_str(&user.id).map_err(|_| ApiError::internal())?;
        let token = Uuid::new_v4().to_string();
        let token_hash = sha256_hex(&token);
        let sid = Uuid::new_v4().to_string();
        let now = now_epoch_secs();
        let expires_at = format!("{:020}", now.saturating_add(self.session_ttl_secs));
        let created_at = format!("{now:020}");

        reg.create_session(&sid, &user.id, &token_hash, &created_at, &expires_at)
            .map_err(|_| ApiError::internal())?;

        Ok((token, UserId(uid), expires_at))
    }

    fn resolve_session(&self, token: &str) -> Result<SessionContext, ApiError> {
        let reg = self.registry.lock().map_err(|_| ApiError::internal())?;
        let token_hash = sha256_hex(token);
        let now = format!("{:020}", now_epoch_secs());
        let sess = reg
            .find_active_session(&token_hash, &now)
            .map_err(|_| ApiError::internal())?
            .ok_or_else(|| ApiError::unauthorized("invalid or expired session"))?;

        let uid = Uuid::parse_str(&sess.user_id).map_err(|_| ApiError::internal())?;
        let is_system_admin = reg
            .is_active_system_admin(&sess.user_id)
            .map_err(|_| ApiError::unauthorized("user inactive"))?;

        Ok(SessionContext {
            session_id: sess.id,
            user_id: UserId(uid),
            is_system_admin,
        })
    }

    fn revoke_session(&self, session_id: &str) -> Result<(), ApiError> {
        let reg = self.registry.lock().map_err(|_| ApiError::internal())?;
        let now = format!("{:020}", now_epoch_secs());
        reg.revoke_session(session_id, &now)
            .map_err(|_| ApiError::internal())
    }

    fn create_user(
        &self,
        username: &str,
        password: &str,
        is_system_admin: bool,
    ) -> Result<UserId, ApiError> {
        let reg = self.registry.lock().map_err(|_| ApiError::internal())?;
        let uid = Uuid::new_v4();
        let now = format!("{:020}", now_epoch_secs());
        reg.create_user(
            &uid.to_string(),
            username,
            username,
            &sha256_hex(password),
            is_system_admin,
            &now,
        )
        .map_err(|_| ApiError::internal())?;
        Ok(UserId(uid))
    }

    fn is_initialized(&self) -> Result<bool, ApiError> {
        Ok(false)
    }

    fn bootstrap_admin(&self, username: &str, password: &str) -> Result<UserId, ApiError> {
        self.create_user(username, password, true)
    }

    fn assign_company(
        &self,
        user_id: UserId,
        company_id: &str,
        role: &str,
    ) -> Result<(), ApiError> {
        let _parsed_role: Role = role
            .parse::<Role>()
            .map_err(|_| ApiError::from(AppError::Validation(format!("invalid role '{role}'"))))?;
        let reg = self.registry.lock().map_err(|_| ApiError::internal())?;
        let now = format!("{:020}", now_epoch_secs());
        reg.assign_user_company(
            &user_id.0.to_string(),
            company_id,
            role.trim(),
            &now,
            "system",
        )
        .map_err(|_| ApiError::internal())
    }

    fn user_company_role(
        &self,
        user_id: UserId,
        company_id: CompanyId,
    ) -> Result<Option<Role>, ApiError> {
        let reg = self.registry.lock().map_err(|_| ApiError::internal())?;
        let raw_role = reg
            .get_user_company_role(&user_id.0.to_string(), company_id.as_str())
            .map_err(|_| ApiError::internal())?;
        match raw_role {
            Some(raw) => raw
                .parse::<Role>()
                .map(Some)
                .map_err(|_| ApiError::internal()),
            None => Ok(None),
        }
    }

    fn is_demo_enabled(&self) -> bool {
        self.demo_enabled
    }

    fn list_users(&self) -> Result<Vec<api::auth::AdminUserDto>, ApiError> {
        let reg = self.registry.lock().map_err(|e| {
            tracing::error!(error = %e, "list_users registry lock failed");
            ApiError::internal()
        })?;
        let rows = reg.list_users().map_err(|e| {
            tracing::error!(error = %e, "list_users query failed");
            ApiError::internal()
        })?;
        Ok(rows
            .into_iter()
            .map(|(id, username, is_system_admin)| api::auth::AdminUserDto {
                id,
                username,
                is_system_admin,
            })
            .collect())
    }

    fn list_companies(&self) -> Result<Vec<api::auth::AdminCompanyDto>, ApiError> {
        let reg = self.registry.lock().map_err(|e| {
            tracing::error!(error = %e, "list_companies registry lock failed");
            ApiError::internal()
        })?;
        let rows = reg.list_companies().map_err(|e| {
            tracing::error!(error = %e, "list_companies query failed");
            ApiError::internal()
        })?;
        Ok(rows
            .into_iter()
            .map(|c| api::auth::AdminCompanyDto {
                id: c.code,
                name: c.name,
                status: format!("{:?}", c.status),
            })
            .collect())
    }

    fn create_company(&self, id: &str, name: &str) -> Result<api::auth::AdminCompanyDto, ApiError> {
        let reg = self.registry.lock().map_err(|_| ApiError::internal())?;
        reg.register_company(id, id, name, &format!("{id}.db"))
            .map_err(|e| ApiError::from(app::AppError::Conflict(e.to_string())))?;
        drop(reg);

        if let Some(dir) = &self.client_db_dir {
            let cfg = store_sqlite::connection::SqliteConfig::default();
            if let Ok(pool) = store_sqlite::pool::ClientPool::new(dir, 4, cfg) {
                let repo = store_sqlite::master_data_repo::SqliteMasterDataRepo::new(
                    std::sync::Arc::new(pool),
                    std::sync::Arc::new(crate::SystemClock),
                );
                const BASE_COA: &[(&str, &str)] = &[
                    ("1111", "Tiền Việt Nam"),
                    ("1112", "Ngoại tệ"),
                    ("1121", "Tiền gửi ngân hàng VND"),
                    ("1122", "Tiền gửi ngân hàng ngoại tệ"),
                    ("131", "Phải thu của khách hàng"),
                    ("1331", "Thuế GTGT được khấu trừ của hàng hóa, dịch vụ"),
                    ("141", "Tạm ứng"),
                    ("152", "Nguyên liệu, vật liệu"),
                    ("156", "Hàng hóa"),
                    ("211", "Tài sản cố định hữu hình"),
                    ("214", "Hao mòn tài sản cố định"),
                    ("242", "Chi phí trả trước"),
                    ("331", "Phải trả cho người bán"),
                    ("3331", "Thuế GTGT phải nộp"),
                    ("3334", "Thuế thu nhập doanh nghiệp"),
                    ("334", "Phải trả người lao động"),
                    ("338", "Phải trả, phải nộp khác"),
                    ("341", "Vay và nợ thuê tài chính"),
                    ("4111", "Vốn góp của chủ sở hữu"),
                    ("4211", "Lợi nhuận sau thuế chưa phân phối năm trước"),
                    ("4212", "Lợi nhuận sau thuế chưa phân phối năm nay"),
                    ("5111", "Doanh thu bán hàng hóa"),
                    ("515", "Doanh thu hoạt động tài chính"),
                    ("632", "Giá vốn hàng bán"),
                    ("635", "Chi phí tài chính"),
                    ("641", "Chi phí bán hàng"),
                    ("642", "Chi phí quản lý doanh nghiệp"),
                    ("711", "Thu nhập khác"),
                    ("811", "Chi phí khác"),
                    ("8211", "Chi phí thuế TNDN hiện hành"),
                    ("911", "Xác định kết quả kinh doanh"),
                ];
                for (code, acc_name) in BASE_COA {
                    let _ = repo.upsert_coa(id, code, acc_name);
                }
            }
        }

        Ok(api::auth::AdminCompanyDto {
            id: id.to_owned(),
            name: name.to_owned(),
            status: "Active".to_owned(),
        })
    }

    fn backup_company_db(&self, company_id: &str) -> Result<api::auth::BackupResponse, ApiError> {
        if company_id.is_empty()
            || company_id.contains('/')
            || company_id.contains('\\')
            || company_id.contains("..")
        {
            return Err(ApiError::from(app::AppError::Validation(
                "invalid company_id".to_owned(),
            )));
        }
        let dir = self.client_db_dir.as_ref().ok_or_else(ApiError::internal)?;
        let src_path = dir.join(format!("{company_id}.db"));
        if !src_path.exists() {
            return Err(ApiError::from(app::AppError::NotFound(format!(
                "client database not found for {company_id}"
            ))));
        }
        let backup_dir = dir.join("backups");
        std::fs::create_dir_all(&backup_dir).map_err(|_| ApiError::internal())?;
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let dst_path = backup_dir.join(format!("{company_id}-{ts}.db"));
        let sha256 = store_sqlite::backup::backup_database(
            &src_path,
            &dst_path,
            &store_sqlite::connection::SqliteConfig::default(),
        )
        .map_err(|e| {
            tracing::error!(error = %e, company_id, "backup_company_db failed");
            ApiError::internal()
        })?;
        Ok(api::auth::BackupResponse {
            company_id: company_id.to_owned(),
            backup_path: dst_path.to_string_lossy().into_owned(),
            sha256,
        })
    }

    fn company_db_health(&self, company_id: &str) -> Result<api::auth::DbHealthResponse, ApiError> {
        if company_id.is_empty()
            || company_id.contains('/')
            || company_id.contains('\\')
            || company_id.contains("..")
        {
            return Err(ApiError::from(app::AppError::Validation(
                "invalid company_id".to_owned(),
            )));
        }
        let dir = self.client_db_dir.as_ref().ok_or_else(ApiError::internal)?;
        let db_path = dir.join(format!("{company_id}.db"));
        if !db_path.exists() {
            return Err(ApiError::from(app::AppError::NotFound(format!(
                "client database not found for {company_id}"
            ))));
        }
        let report = store_sqlite::backup::check_db_health(
            &db_path,
            &store_sqlite::connection::SqliteConfig::default(),
        )
        .map_err(|e| {
            tracing::error!(error = %e, company_id, "company_db_health failed");
            ApiError::internal()
        })?;
        Ok(api::auth::DbHealthResponse {
            company_id: company_id.to_owned(),
            integrity_ok: report.integrity_ok,
            db_size_bytes: report.db_size_bytes,
            wal_size_bytes: report.wal_size_bytes,
            schema_version: report.schema_version,
        })
    }

    fn list_legal_instruments(&self) -> Result<Vec<api::auth::LegalInstrumentDto>, ApiError> {
        let reg = self.registry.lock().map_err(|_| ApiError::internal())?;
        let rows = store_sqlite::regulatory_repo::list_legal_instruments(reg.conn())
            .map_err(|_| ApiError::internal())?;
        Ok(rows
            .into_iter()
            .map(|r| api::auth::LegalInstrumentDto {
                id: r.id,
                doc_number: r.doc_number,
                title_vi: r.title_vi,
                issuing_authority: r.issuing_authority,
                effective_date: r.effective_date,
                expiry_date: r.expiry_date,
                status: r.status,
                source_url: r.source_url,
            })
            .collect())
    }

    fn list_regulatory_datasets(&self) -> Result<Vec<api::auth::RegulatoryDatasetDto>, ApiError> {
        let reg = self.registry.lock().map_err(|_| ApiError::internal())?;
        let rows = store_sqlite::regulatory_repo::list_regulatory_datasets(reg.conn())
            .map_err(|_| ApiError::internal())?;
        Ok(rows
            .into_iter()
            .map(|r| api::auth::RegulatoryDatasetDto {
                id: r.id,
                code: r.code,
                version: r.version,
                regime_code: r.regime_code,
                title_vi: r.title_vi,
                effective_from: r.effective_from,
                effective_to: r.effective_to,
                status: r.status,
                checksum: r.checksum,
                legal_instrument_id: r.legal_instrument_id,
            })
            .collect())
    }

    fn list_dataset_coa(
        &self,
        dataset_id: &str,
    ) -> Result<Vec<api::auth::RegulatoryCoaDto>, ApiError> {
        let reg = self.registry.lock().map_err(|_| ApiError::internal())?;
        let rows = store_sqlite::regulatory_repo::list_dataset_coa(reg.conn(), dataset_id)
            .map_err(|_| ApiError::internal())?;
        Ok(rows
            .into_iter()
            .map(|r| api::auth::RegulatoryCoaDto {
                account_code: r.account_code,
                name_vi: r.name_vi,
                level: r.level,
                parent_code: r.parent_code,
                normal_balance: r.normal_balance,
            })
            .collect())
    }

    fn list_system_master_data(
        &self,
        category: Option<&str>,
    ) -> Result<Vec<api::auth::SystemMasterItemDto>, ApiError> {
        let reg = self.registry.lock().map_err(|e| {
            tracing::error!(error = %e, "list_system_master_data lock failed");
            ApiError::internal()
        })?;
        let rows = reg.list_system_master_data(category).map_err(|e| {
            tracing::error!(error = %e, "list_system_master_data query failed");
            ApiError::internal()
        })?;
        Ok(rows
            .into_iter()
            .map(
                |(
                    category,
                    version,
                    code,
                    name_vi,
                    name_en,
                    metadata_json,
                    is_active,
                    sort_order,
                )| {
                    api::auth::SystemMasterItemDto {
                        category,
                        version,
                        code,
                        name_vi,
                        name_en,
                        metadata_json,
                        is_active,
                        sort_order,
                    }
                },
            )
            .collect())
    }

    fn update_user(
        &self,
        user_id: &str,
        is_active: Option<bool>,
        password: Option<&str>,
    ) -> Result<(), ApiError> {
        let reg = self.registry.lock().map_err(|e| {
            tracing::error!(error = %e, "update_user lock failed");
            ApiError::internal()
        })?;
        if let Some(active) = is_active {
            reg.set_user_active(user_id, active).map_err(|e| {
                tracing::error!(error = %e, "set_user_active failed");
                ApiError::internal()
            })?;
        }
        if let Some(pw) = password {
            let trimmed = pw.trim();
            if trimmed.is_empty() {
                return Err(ApiError::from(app::AppError::Validation(
                    "password cannot be empty".to_owned(),
                )));
            }
            let hash = sha256_hex(trimmed);
            reg.reset_user_password(user_id, &hash).map_err(|e| {
                tracing::error!(error = %e, "reset_user_password failed");
                ApiError::internal()
            })?;
        }
        Ok(())
    }

    fn revoke_assignment(&self, user_id: &str, company_id: &str) -> Result<(), ApiError> {
        let reg = self.registry.lock().map_err(|e| {
            tracing::error!(error = %e, "revoke_assignment lock failed");
            ApiError::internal()
        })?;
        reg.revoke_user_company(user_id, company_id).map_err(|e| {
            tracing::error!(error = %e, "revoke_user_company failed");
            ApiError::internal()
        })?;
        Ok(())
    }

    fn demo_login(&self, role: Option<&str>) -> Result<(String, UserId, String), ApiError> {
        if !self.demo_enabled {
            return Err(ApiError::forbidden("demo mode disabled"));
        }
        let target_username = demo_username_for_role(role)?;
        let reg = self.registry.lock().map_err(|_| ApiError::internal())?;
        let user = reg
            .find_user_by_username(target_username)
            .map_err(|_| ApiError::internal())?
            .ok_or_else(|| {
                ApiError::from(AppError::NotFound(
                    "DEMO_NOT_SEEDED: run tools seed-demo first".to_owned(),
                ))
            })?;
        let user_id = UserId(uuid::Uuid::parse_str(&user.id).map_err(|_| ApiError::internal())?);
        let token = uuid::Uuid::new_v4().to_string();
        let token_hash = sha256_hex(&token);
        let now = now_epoch_secs();
        let expires = now.saturating_add(self.session_ttl_secs);
        let expires_str = format!("{expires:020}");
        reg.create_session(
            &uuid::Uuid::new_v4().to_string(),
            &user.id,
            &token_hash,
            &format!("{now:020}"),
            &expires_str,
        )
        .map_err(|_| ApiError::internal())?;
        Ok((token, user_id, expires_str))
    }

    fn demo_switch_role(
        &self,
        current_session_id: &str,
        current_user_id: UserId,
        role: &str,
    ) -> Result<(String, UserId, String), ApiError> {
        if !self.demo_enabled {
            return Err(ApiError::forbidden("demo mode disabled"));
        }
        let target_username = demo_username_for_role(Some(role))?;
        let reg = self.registry.lock().map_err(|_| ApiError::internal())?;
        let current_uid_str = current_user_id.0.to_string();
        let is_demo_user = ["demo_admin", "demo_accountant", "demo_viewer"]
            .iter()
            .any(|uname| {
                reg.find_user_by_username(uname)
                    .ok()
                    .flatten()
                    .is_some_and(|u| u.id == current_uid_str)
            });
        if !is_demo_user {
            return Err(ApiError::forbidden("not a demo session"));
        }
        let now = now_epoch_secs();
        let _ = reg.revoke_session(current_session_id, &format!("{now:020}"));

        let user = reg
            .find_user_by_username(target_username)
            .map_err(|_| ApiError::internal())?
            .ok_or_else(|| {
                ApiError::from(AppError::NotFound(
                    "DEMO_NOT_SEEDED: run tools seed-demo first".to_owned(),
                ))
            })?;
        let user_id = UserId(uuid::Uuid::parse_str(&user.id).map_err(|_| ApiError::internal())?);
        let token = uuid::Uuid::new_v4().to_string();
        let token_hash = sha256_hex(&token);
        let expires = now.saturating_add(self.session_ttl_secs);
        let expires_str = format!("{expires:020}");
        reg.create_session(
            &uuid::Uuid::new_v4().to_string(),
            &user.id,
            &token_hash,
            &format!("{now:020}"),
            &expires_str,
        )
        .map_err(|_| ApiError::internal())?;
        Ok((token, user_id, expires_str))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;
    use store_sqlite::connection::SqliteConfig;
    use tempfile::tempdir;

    #[test]
    fn registry_auth_backend_login_resolve_and_logout() {
        let dir = tempdir().expect("tempdir");
        let reg = RegistryStore::open(&dir.path().join("registry.db"), &SqliteConfig::default())
            .expect("open");
        let backend = RegistryAuthBackend::new(reg, 3600);

        let uid = backend
            .create_user("admin", "pw123", true)
            .expect("create user");
        let (token, login_uid, _) = backend.login("admin", "pw123").expect("login");
        assert_eq!(uid, login_uid);

        let ctx = backend.resolve_session(&token).expect("resolve");
        assert!(ctx.is_system_admin);

        backend.revoke_session(&ctx.session_id).expect("revoke");
        assert!(backend.resolve_session(&token).is_err());
    }

    #[test]
    fn assign_company_validates_role_and_resolves_user_company_role() {
        let dir = tempdir().expect("tempdir");
        let reg = RegistryStore::open(&dir.path().join("registry.db"), &SqliteConfig::default())
            .expect("open");
        let cid = CompanyId::new("0101234567");
        reg.register_company(
            &cid.to_string(),
            "PILOT-01",
            "Pilot Co",
            "2027-07-15T00:00:00Z",
        )
        .expect("register company");

        let backend = RegistryAuthBackend::new(reg, 3600);
        let uid = backend
            .create_user("accountant", "pw123", false)
            .expect("create user");

        assert_eq!(
            backend.user_company_role(uid, cid).expect("unassigned"),
            None
        );

        let err = backend
            .assign_company(uid, &cid.to_string(), "SuperHacker")
            .expect_err("invalid role must fail");
        assert_eq!(err.status, StatusCode::BAD_REQUEST);
        assert_eq!(err.code, "VALIDATION_ERROR");

        backend
            .assign_company(uid, &cid.to_string(), "ClientAccountant")
            .expect("assign valid role");
        assert_eq!(
            backend.user_company_role(uid, cid).expect("assigned role"),
            Some(Role::ClientAccountant)
        );
    }
}
