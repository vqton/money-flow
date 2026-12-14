-- Unified Partners (Customers / Suppliers) directory for Master Data
CREATE TABLE IF NOT EXISTS partners (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    code TEXT NOT NULL,
    name TEXT NOT NULL,
    kind TEXT NOT NULL DEFAULT 'BOTH' CHECK (kind IN ('CUSTOMER', 'SUPPLIER', 'BOTH')),
    created_at TEXT NOT NULL,
    UNIQUE (company_id, code)
);
