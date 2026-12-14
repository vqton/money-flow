-- P8 E-Invoice Online-Only (`SPEC-EINV-001`)

CREATE TABLE IF NOT EXISTS e_invoices (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    symbol TEXT NOT NULL,
    invoice_no TEXT NOT NULL,
    total_amount TEXT NOT NULL,
    idempotency_key TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'ISSUED' CHECK (status IN ('DRAFT', 'ISSUED', 'ADJUSTED', 'CANCELLED')),
    UNIQUE (company_id, idempotency_key)
);
