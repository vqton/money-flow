use rusqlite::params;
use store_sqlite::connection::SqliteConfig;
use store_sqlite::migrate::{CLIENT_MIGRATIONS, REGISTRY_MIGRATIONS, run_migrations};
use store_sqlite::regulatory_repo::{
    list_dataset_coa, list_legal_instruments, list_regulatory_datasets, provision_client_regime,
};
use tempfile::tempdir;

#[test]
fn layer2_catalog_seeded_and_provisions_clients_idempotently() {
    let dir = tempdir().expect("tempdir");
    let cfg = SqliteConfig::default();

    let mut reg = store_sqlite::connection::open_connection(&dir.path().join("registry.db"), &cfg)
        .expect("reg");
    run_migrations(&mut reg, REGISTRY_MIGRATIONS).expect("migrate_registry");

    let instruments = list_legal_instruments(&reg).expect("instruments");
    assert!(instruments.iter().any(|i| i.doc_number == "99/2025/TT-BTC"));
    assert!(
        instruments
            .iter()
            .any(|i| i.doc_number == "133/2016/TT-BTC")
    );

    let datasets = list_regulatory_datasets(&reg).expect("datasets");
    assert!(datasets.iter().any(|d| d.id == "DS-TT99-2025-V1"));
    assert!(datasets.iter().any(|d| d.id == "DS-TT133-2016-V1"));

    let tt99_coa = list_dataset_coa(&reg, "DS-TT99-2025-V1").expect("tt99 coa");
    assert!(tt99_coa.len() >= 30);

    // Multi-client isolation: Client A uses TT99_2025, Client B uses TT133_2016.
    let mut client_a =
        store_sqlite::connection::open_connection(&dir.path().join("A.db"), &cfg).expect("A");
    run_migrations(&mut client_a, &CLIENT_MIGRATIONS).expect("migrate A");
    // Pre-existing client-owned account must NOT be overwritten.
    client_a
        .execute(
            "INSERT INTO accounts (company_id, code, name, normal_balance) VALUES ('A', '1111', 'Quỹ tiền mặt tùy chỉnh', 'DEBIT')",
            [],
        )
        .expect("custom 1111");

    let inserted_a =
        provision_client_regime(&reg, &client_a, "A", "DS-TT99-2025-V1", "chief").expect("prov A");
    assert!(inserted_a >= 29);

    let custom_name: String = client_a
        .query_row(
            "SELECT name FROM accounts WHERE company_id = 'A' AND code = '1111'",
            [],
            |r| r.get(0),
        )
        .expect("query 1111");
    assert_eq!(custom_name, "Quỹ tiền mặt tùy chỉnh");

    // Idempotent re-run inserts 0 new rows.
    let rerun_a =
        provision_client_regime(&reg, &client_a, "A", "DS-TT99-2025-V1", "chief").expect("rerun A");
    assert_eq!(rerun_a, 0);

    let mut client_b =
        store_sqlite::connection::open_connection(&dir.path().join("B.db"), &cfg).expect("B");
    run_migrations(&mut client_b, &CLIENT_MIGRATIONS).expect("migrate B");
    provision_client_regime(&reg, &client_b, "B", "DS-TT133-2016-V1", "chief").expect("prov B");

    let regime_b: String = client_b
        .query_row(
            "SELECT regime_code FROM client_regulatory_profiles WHERE company_id = ?1",
            params!["B"],
            |r| r.get(0),
        )
        .expect("regime B");
    assert_eq!(regime_b, "TT133_2016");
}
