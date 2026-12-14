-- Company Setup Params & Opening Balances (`SPEC-MIG-001`, MISA/FAO Mainflow Alignment)

CREATE TABLE IF NOT EXISTS company_settings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL UNIQUE,
    regime TEXT NOT NULL DEFAULT 'TT99' CHECK (regime IN ('TT99', 'TT133')),
    costing_method TEXT NOT NULL DEFAULT 'WEIGHTED_AVG_MONTHLY'
        CHECK (costing_method IN ('FIFO', 'WEIGHTED_AVG_PERPETUAL', 'WEIGHTED_AVG_MONTHLY', 'SPECIFIC_ID')),
    vat_method TEXT NOT NULL DEFAULT 'DEDUCTION' CHECK (vat_method IN ('DEDUCTION', 'DIRECT')),
    fiscal_year_start_month INTEGER NOT NULL DEFAULT 1 CHECK (fiscal_year_start_month BETWEEN 1 AND 12)
);

CREATE TABLE IF NOT EXISTS opening_balances (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    account_code TEXT NOT NULL,
    debit TEXT NOT NULL DEFAULT '0',
    credit TEXT NOT NULL DEFAULT '0',
    cutover_date TEXT NOT NULL,
    UNIQUE (company_id, account_code, cutover_date)
);
