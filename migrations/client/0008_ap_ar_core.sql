-- P4 AP & AR Core (`SPEC-AP-001`, `SPEC-AR-001`)

CREATE TABLE IF NOT EXISTS ap_suppliers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    tax_code TEXT NOT NULL,
    name TEXT NOT NULL,
    is_foreign INTEGER NOT NULL DEFAULT 0 CHECK (is_foreign IN (0, 1)),
    is_related_party INTEGER NOT NULL DEFAULT 0 CHECK (is_related_party IN (0, 1)),
    active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE TABLE IF NOT EXISTS ap_vendor_bills (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    supplier_id INTEGER NOT NULL REFERENCES ap_suppliers(id),
    bill_no TEXT NOT NULL,
    total_amount TEXT NOT NULL,
    outstanding_amount TEXT NOT NULL,
    due_date TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'POSTED', 'VOIDED')),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    UNIQUE (company_id, supplier_id, bill_no)
);

CREATE TABLE IF NOT EXISTS ar_customers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    tax_code TEXT NOT NULL,
    name TEXT NOT NULL,
    credit_limit TEXT NOT NULL DEFAULT '0',
    payment_terms_days INTEGER NOT NULL DEFAULT 30 CHECK (payment_terms_days >= 0),
    active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE TABLE IF NOT EXISTS ar_sales_invoices (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    customer_id INTEGER NOT NULL REFERENCES ar_customers(id),
    invoice_no TEXT NOT NULL,
    total_amount TEXT NOT NULL,
    outstanding_amount TEXT NOT NULL,
    due_date TEXT NOT NULL,
    recognition_mode TEXT NOT NULL DEFAULT 'IMMEDIATE' CHECK (recognition_mode IN ('IMMEDIATE', 'DEFERRED_3387')),
    status TEXT NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'POSTED', 'VOIDED')),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    UNIQUE (company_id, invoice_no)
);

CREATE INDEX IF NOT EXISTS idx_ap_bills_company_status ON ap_vendor_bills(company_id, status);
CREATE INDEX IF NOT EXISTS idx_ar_invoices_company_status ON ar_sales_invoices(company_id, status);
