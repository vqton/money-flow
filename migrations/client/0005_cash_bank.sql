-- Per-client Cash & Bank tables and non-destructive triggers (SPEC-CASH-001).
CREATE TABLE IF NOT EXISTS bank_accounts (
    id TEXT PRIMARY KEY NOT NULL,
    company_id TEXT NOT NULL,
    bank_acc_no TEXT NOT NULL,
    bank_name TEXT NOT NULL,
    currency_code TEXT NOT NULL,
    gl_account_code TEXT NOT NULL,
    overdraft_limit TEXT NOT NULL DEFAULT '0',
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    UNIQUE(company_id, bank_acc_no)
);

CREATE TABLE IF NOT EXISTS cash_vouchers (
    id TEXT PRIMARY KEY NOT NULL,
    company_id TEXT NOT NULL,
    kind TEXT NOT NULL,
    payment_method TEXT NOT NULL,
    bank_account_id TEXT REFERENCES bank_accounts(id),
    cash_account_code TEXT NOT NULL,
    counterpart_account_code TEXT NOT NULL,
    currency_code TEXT NOT NULL,
    orig_amount TEXT NOT NULL,
    fx_rate TEXT NOT NULL,
    amount_vnd TEXT NOT NULL,
    posting_date TEXT NOT NULL,
    period_year INTEGER NOT NULL,
    period_month INTEGER NOT NULL,
    description TEXT NOT NULL,
    supplier_tax_code TEXT,
    invoice_ref TEXT,
    vat_deductible INTEGER NOT NULL DEFAULT 1,
    cit_deductible INTEGER NOT NULL DEFAULT 1,
    compliance_reason TEXT,
    status TEXT NOT NULL,
    gl_voucher_id TEXT REFERENCES vouchers(id),
    voucher_number TEXT,
    maker_id TEXT NOT NULL,
    checker_id TEXT,
    voided_by TEXT,
    void_reason TEXT,
    created_at TEXT NOT NULL,
    posted_at TEXT,
    voided_at TEXT
);

CREATE TRIGGER IF NOT EXISTS trg_cash_vouchers_no_delete BEFORE DELETE ON cash_vouchers
BEGIN
    SELECT RAISE(ABORT, 'cash_vouchers are non-destructive');
END;

CREATE INDEX IF NOT EXISTS idx_cash_vouchers_supplier_day
    ON cash_vouchers(company_id, supplier_tax_code, posting_date, status);

CREATE TABLE IF NOT EXISTS bank_statement_lines (
    id TEXT PRIMARY KEY NOT NULL,
    company_id TEXT NOT NULL,
    bank_account_id TEXT NOT NULL REFERENCES bank_accounts(id),
    tx_date TEXT NOT NULL,
    is_credit INTEGER NOT NULL,
    amount TEXT NOT NULL,
    description TEXT NOT NULL,
    reference TEXT,
    status TEXT NOT NULL DEFAULT 'UNMATCHED',
    matched_cash_voucher_id TEXT REFERENCES cash_vouchers(id),
    imported_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_bank_statement_lines_lookup
    ON bank_statement_lines(company_id, bank_account_id, status, tx_date);
