-- Per-client GL core tables and non-destructive triggers (SPEC-GL-001).
CREATE TABLE IF NOT EXISTS company_gl_config (
    company_id TEXT PRIMARY KEY NOT NULL,
    regime TEXT NOT NULL,
    functional_currency TEXT NOT NULL,
    approval_threshold TEXT
);

CREATE TABLE IF NOT EXISTS accounts (
    company_id TEXT NOT NULL,
    code TEXT NOT NULL,
    name TEXT NOT NULL,
    normal_balance TEXT NOT NULL,
    PRIMARY KEY (company_id, code)
);

CREATE TABLE IF NOT EXISTS accounting_periods (
    company_id TEXT NOT NULL,
    year INTEGER NOT NULL,
    month INTEGER NOT NULL,
    is_closed INTEGER NOT NULL DEFAULT 0,
    closed_by TEXT,
    closed_at TEXT,
    PRIMARY KEY (company_id, year, month)
);

CREATE TABLE IF NOT EXISTS voucher_sequences (
    company_id TEXT NOT NULL,
    voucher_type TEXT NOT NULL,
    period_year INTEGER NOT NULL,
    period_month INTEGER NOT NULL,
    last_seq INTEGER NOT NULL,
    PRIMARY KEY (company_id, voucher_type, period_year, period_month)
);

CREATE TABLE IF NOT EXISTS vouchers (
    id TEXT PRIMARY KEY NOT NULL,
    company_id TEXT NOT NULL,
    voucher_type TEXT NOT NULL,
    voucher_number TEXT,
    period_year INTEGER NOT NULL,
    period_month INTEGER NOT NULL,
    posting_date TEXT NOT NULL,
    description TEXT NOT NULL,
    status TEXT NOT NULL,
    intercompany INTEGER NOT NULL DEFAULT 0,
    maker_id TEXT NOT NULL,
    checker_id TEXT,
    voided_by TEXT,
    void_reason TEXT,
    created_at TEXT NOT NULL,
    posted_at TEXT,
    voided_at TEXT
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_vouchers_unique_number
    ON vouchers(company_id, voucher_type, period_year, period_month, voucher_number)
    WHERE voucher_number IS NOT NULL;

CREATE TABLE IF NOT EXISTS voucher_lines (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    voucher_id TEXT NOT NULL REFERENCES vouchers(id),
    company_id TEXT NOT NULL,
    line_no INTEGER NOT NULL,
    account_code TEXT NOT NULL,
    currency_code TEXT NOT NULL,
    orig_amount TEXT NOT NULL,
    fx_rate TEXT NOT NULL,
    debit TEXT NOT NULL,
    credit TEXT NOT NULL,
    dim_dept TEXT,
    dim_project TEXT,
    branch_id TEXT
);

CREATE TRIGGER IF NOT EXISTS trg_vouchers_no_delete BEFORE DELETE ON vouchers
BEGIN
    SELECT RAISE(ABORT, 'vouchers are non-destructive');
END;

CREATE TRIGGER IF NOT EXISTS trg_voucher_lines_no_delete BEFORE DELETE ON voucher_lines
BEGIN
    SELECT RAISE(ABORT, 'voucher_lines are non-destructive');
END;
