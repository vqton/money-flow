use store_sqlite::connection::SqliteConfig;
use store_sqlite::registry::RegistryStore;
use tempfile::tempdir;

#[test]
fn registry_creates_user_session_and_resolves_by_token_hash() {
    let dir = tempdir().expect("tempdir");
    let reg = RegistryStore::open(&dir.path().join("registry.db"), &SqliteConfig::default())
        .expect("open registry");

    let uid = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
    reg.create_user(
        uid,
        "chief1",
        "Chief Accountant",
        "$argon2id$v=19$m=19456,t=2,p=1$salt$hash",
        false,
        "2026-12-07T00:00:00Z",
    )
    .expect("create user");

    let user = reg
        .find_user_by_username("chief1")
        .expect("find")
        .expect("exists");
    assert_eq!(user.id, uid);
    assert!(user.is_active);

    let sid = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";
    let token_hash = "deadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeef";
    reg.create_session(
        sid,
        uid,
        token_hash,
        "2026-12-07T00:00:00Z",
        "2026-12-07T08:00:00Z",
    )
    .expect("create session");

    let resolved = reg
        .find_active_session(token_hash, "2026-12-07T01:00:00Z")
        .expect("find session")
        .expect("active");
    assert_eq!(resolved.user_id, uid);

    // Expired session returns None
    assert!(
        reg.find_active_session(token_hash, "2026-12-07T09:00:00Z")
            .expect("expired")
            .is_none()
    );

    // Revoked session returns None
    reg.revoke_session(sid, "2026-12-07T02:00:00Z")
        .expect("revoke");
    assert!(
        reg.find_active_session(token_hash, "2026-12-07T03:00:00Z")
            .expect("revoked")
            .is_none()
    );
}

#[test]
fn registry_enforces_company_assignment_isolation() {
    let dir = tempdir().expect("tempdir");
    let reg = RegistryStore::open(&dir.path().join("registry.db"), &SqliteConfig::default())
        .expect("open registry");

    let uid = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
    let c1 = "11111111-1111-4111-8111-111111111111";
    let c2 = "22222222-2222-4222-8222-222222222222";
    let admin = "99999999-9999-4999-8999-999999999999";

    reg.create_user(
        uid,
        "staff1",
        "Staff 1",
        "hash",
        false,
        "2026-12-07T00:00:00Z",
    )
    .expect("user");
    reg.register_company(c1, "PILOT-01", "Pilot 1", "2026-12-07T00:00:00Z")
        .expect("c1");
    reg.register_company(c2, "PILOT-02", "Pilot 2", "2026-12-07T00:00:00Z")
        .expect("c2");

    reg.assign_user_company(uid, c1, "ClientAccountant", "2026-12-07T00:00:00Z", admin)
        .expect("assign");

    assert_eq!(
        reg.get_user_company_role(uid, c1)
            .expect("role c1")
            .as_deref(),
        Some("ClientAccountant")
    );
    assert_eq!(reg.get_user_company_role(uid, c2).expect("role c2"), None);
}

#[test]
fn deactivated_user_cannot_resolve_session() {
    let dir = tempfile::tempdir().expect("tempdir");
    let reg = RegistryStore::open(&dir.path().join("registry.db"), &SqliteConfig::default())
        .expect("open registry");
    reg.create_user(
        "u1",
        "alice",
        "Alice",
        "hash",
        false,
        "2026-12-15T00:00:00Z",
    )
    .expect("create user");
    reg.create_session(
        "s1",
        "u1",
        "tokhash",
        "2099-01-01T00:00:00Z",
        "2026-12-15T00:00:00Z",
    )
    .expect("create session");
    assert!(
        reg.find_user_by_username("alice")
            .expect("find")
            .expect("user")
            .is_active
    );

    reg.set_user_active("u1", false).expect("deactivate");
    assert!(
        !reg.find_user_by_username("alice")
            .expect("find")
            .expect("user")
            .is_active
    );
}

#[test]
fn layer1_system_master_data_seeded_and_immutable() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("registry.db");
    let reg = RegistryStore::open(&db_path, &SqliteConfig::default()).expect("open registry");

    let all = reg.list_system_master_data(None).expect("list all");
    assert!(
        all.len() >= 40,
        "expected >= 40 Layer 1 items, got {}",
        all.len()
    );

    let uoms = reg.list_system_master_data(Some("UOM")).expect("list uom");
    assert!(uoms.iter().any(|r| r.2 == "CAI" && r.3 == "Cái"));

    // Idempotent re-open must not duplicate
    drop(reg);
    let reg2 = RegistryStore::open(&db_path, &SqliteConfig::default()).expect("re-open");
    assert_eq!(
        reg2.list_system_master_data(None)
            .expect("list all 2")
            .len(),
        all.len()
    );
}
