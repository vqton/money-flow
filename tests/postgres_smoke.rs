//! Live PostgreSQL 16 smoke test (run with `cargo test --test postgres_smoke -- --ignored --nocapture`).

use accounting::{
    config::AppConfig,
    configure_routes,
    firm::{
        auth::hash_password,
        db::{connect_control_pool, run_control_migrations},
    },
};
use actix_web::{App, test, web};
use sqlx::postgres::PgPoolOptions;

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn live_postgres_control_plane_smoke() {
    let admin_url = "postgres://dev:123456@127.0.0.1:5432/postgres";
    let admin_pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(admin_url)
        .await
        .expect("connect to postgres admin db");

    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pg_database WHERE datname = $1)")
            .bind("accounting_control")
            .fetch_one(&admin_pool)
            .await
            .expect("check accounting_control");

    if !exists {
        sqlx::query(r#"CREATE DATABASE "accounting_control" ENCODING 'UTF8'"#)
            .execute(&admin_pool)
            .await
            .expect("create accounting_control");
    }

    let cfg = AppConfig::from_env();
    let pool = connect_control_pool(&cfg)
        .await
        .expect("connect accounting_control");
    run_control_migrations(&pool)
        .await
        .expect("run control migrations");

    let hash = hash_password("admin123").expect("hash password");
    sqlx::query(
        "INSERT INTO provider_users (username, password_hash, full_name, is_active)
         VALUES ($1, $2, $3, TRUE)
         ON CONFLICT (username) DO NOTHING",
    )
    .bind("owner")
    .bind(&hash)
    .bind("Chief Accountant")
    .execute(&pool)
    .await
    .expect("seed owner user");

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(cfg))
            .configure(configure_routes),
    )
    .await;

    let req = test::TestRequest::get()
        .uri("/api/v1/ops/readiness")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert!(
        resp.status().is_success(),
        "readiness failed: {:?}",
        resp.status()
    );
}
