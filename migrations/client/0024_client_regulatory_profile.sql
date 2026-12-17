-- Client Regulatory Profile (Layer 2 -> Layer 3 binding in {company_id}.db)
CREATE TABLE IF NOT EXISTS client_regulatory_profiles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL UNIQUE,
    regime_code TEXT NOT NULL,
    dataset_version TEXT NOT NULL,
    effective_from TEXT NOT NULL,
    approved_by TEXT NOT NULL DEFAULT '',
    approved_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    installed_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);
