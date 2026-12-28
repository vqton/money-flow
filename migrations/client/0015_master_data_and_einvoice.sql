-- Chặn 2A: Master Data (UOMs, Departments, Employees, Exchange Rates) & E-Invoice Metadata

CREATE TABLE IF NOT EXISTS uoms (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    code VARCHAR(16) NOT NULL,
    name VARCHAR(64) NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    UNIQUE (company_id, code)
);

CREATE TABLE IF NOT EXISTS departments (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    code VARCHAR(32) NOT NULL,
    name VARCHAR(128) NOT NULL,
    default_expense_account VARCHAR(32) NOT NULL DEFAULT '642',
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    UNIQUE (company_id, code)
);

CREATE TABLE IF NOT EXISTS employees (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    code VARCHAR(32) NOT NULL,
    full_name VARCHAR(128) NOT NULL,
    department_id BIGINT NULL REFERENCES departments(id),
    base_salary NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (base_salary >= 0),
    insurance_salary NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (insurance_salary >= 0),
    dependents_count INT NOT NULL DEFAULT 0 CHECK (dependents_count >= 0),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    UNIQUE (company_id, code)
);

CREATE TABLE IF NOT EXISTS exchange_rates (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    currency_code VARCHAR(8) NOT NULL,
    rate_date DATE NOT NULL,
    rate NUMERIC(18,4) NOT NULL CHECK (rate > 0),
    UNIQUE (company_id, currency_code, rate_date)
);

ALTER TABLE vouchers
    ADD COLUMN IF NOT EXISTS invoice_serial VARCHAR(32) NULL,
    ADD COLUMN IF NOT EXISTS invoice_no VARCHAR(32) NULL,
    ADD COLUMN IF NOT EXISTS invoice_date DATE NULL,
    ADD COLUMN IF NOT EXISTS partner_tax_code VARCHAR(20) NULL;

CREATE INDEX IF NOT EXISTS idx_vouchers_posted_date
    ON vouchers (company_id, posting_date)
    WHERE status IN ('POSTED', 'REVERSED');

CREATE INDEX IF NOT EXISTS idx_vouchers_einvoice
    ON vouchers (company_id, invoice_date, invoice_no)
    WHERE invoice_no IS NOT NULL;
