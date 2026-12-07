-- Tenant company catalog in registry.db (SPEC-FND-001).
CREATE TABLE IF NOT EXISTS companies (
    id TEXT PRIMARY KEY NOT NULL,
    code TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    db_filename TEXT NOT NULL UNIQUE,
    status TEXT NOT NULL DEFAULT 'ACTIVE',
    schema_version INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL
);
