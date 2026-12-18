//! Live PostgreSQL audit transaction atomicity test (F-03).
//! Run with: `cargo test --test period_and_audit -- --ignored --nocapture`

use accounting::{
    config::AppConfig,
    firm::db::{connect_control_pool, run_control_migrations},
};

#[actix_web::test]
#[ignore = "requires local PostgreSQL on 127.0.0.1:5432 (dev/123456)"]
async fn firm_audit_transaction_rollback_leaves_no_partial_state() {
    let cfg = AppConfig::from_env();
    let pool = connect_control_pool(&cfg)
        .await
        .expect("connect accounting_control");
    run_control_migrations(&pool)
        .await
        .expect("run control migrations");

    let marker = "ROLLBACK_TEST_0300000099";
    let mut tx = pool.begin().await.expect("begin tx");
    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, company_id, action, details)
         VALUES ($1, $2, $3, $4::jsonb)",
    )
    .bind(1_i64)
    .bind("0300000099")
    .bind("CONFIG_UPDATE")
    .bind(format!(r#"{{"marker":"{marker}"}}"#))
    .execute(&mut *tx)
    .await
    .expect("insert audit inside tx");

    // Simulate failure -> rollback
    tx.rollback().await.expect("rollback tx");

    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM operational_audit_logs WHERE details->>'marker' = $1",
    )
    .bind(marker)
    .fetch_one(&pool)
    .await
    .expect("query audit count");
    assert_eq!(count, 0, "rolled-back transaction must leave 0 audit rows");

    // Successful audit persistence & client isolation (R-04)
    let commit_marker = "COMMIT_TEST_0300000001";
    sqlx::query("DELETE FROM operational_audit_logs WHERE details->>'marker' = $1")
        .bind(commit_marker)
        .execute(&pool)
        .await
        .expect("cleanup prior test marker");
    let mut tx_ok = pool.begin().await.expect("begin commit tx");
    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, company_id, action, details)
         VALUES ($1, $2, $3, $4::jsonb)",
    )
    .bind(1_i64)
    .bind("0300000001")
    .bind("CONFIG_UPDATE")
    .bind(format!(r#"{{"marker":"{commit_marker}"}}"#))
    .execute(&mut *tx_ok)
    .await
    .expect("insert audit");
    tx_ok.commit().await.expect("commit tx");

    let count_a: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM operational_audit_logs WHERE company_id = '0300000001' AND details->>'marker' = $1",
    )
    .bind(commit_marker)
    .fetch_one(&pool)
    .await
    .expect("query client A audit");
    let count_b: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM operational_audit_logs WHERE company_id = '0300000002' AND details->>'marker' = $1",
    )
    .bind(commit_marker)
    .fetch_one(&pool)
    .await
    .expect("query client B audit");
    assert_eq!(count_a, 1);
    assert_eq!(count_b, 0);
}
