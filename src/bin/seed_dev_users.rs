//! Dev-only CLI to seed standard RBAC accounts (`ADMIN`, `CHIEF_ACCOUNTANT`, `ACCOUNTANT`) into the Control Plane.

use accounting::{
    config::AppConfig,
    firm::{
        auth::{ProviderRole, hash_password},
        db::{connect_control_pool, run_control_migrations},
    },
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();
    let cfg = AppConfig::from_env();
    let pool = connect_control_pool(&cfg).await?;
    run_control_migrations(&pool).await?;

    let dev_password =
        std::env::var("SEED_DEV_PASSWORD").unwrap_or_else(|_| "DevPass@2026".to_string());
    let pw_hash = hash_password(&dev_password)?;

    let accounts = [
        ("admin_dev", "Quản trị viên (Dev)", ProviderRole::Admin),
        (
            "chief_dev",
            "Kế toán trưởng (Dev)",
            ProviderRole::ChiefAccountant,
        ),
        (
            "accountant_dev",
            "Kế toán viên (Dev)",
            ProviderRole::Accountant,
        ),
    ];

    for (username, full_name, role) in accounts {
        sqlx::query(
            "INSERT INTO provider_users (username, password_hash, full_name, role, is_active)
             VALUES ($1, $2, $3, $4, TRUE)
             ON CONFLICT (username) DO UPDATE SET
               password_hash = EXCLUDED.password_hash,
               full_name = EXCLUDED.full_name,
               role = EXCLUDED.role,
               is_active = TRUE",
        )
        .bind(username)
        .bind(&pw_hash)
        .bind(full_name)
        .bind(role.as_str())
        .execute(&pool)
        .await?;
        println!("Seeded {username} ({})", role.as_str());
    }

    Ok(())
}
