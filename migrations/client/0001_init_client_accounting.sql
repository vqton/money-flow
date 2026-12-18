-- Client Accounting Plane (PostgreSQL) — Initial Schema
-- Every business table retains company_id (MST) as a second isolation layer.

CREATE TABLE IF NOT EXISTS company_profile (
    company_id VARCHAR(20) PRIMARY KEY,
    legal_name VARCHAR(255) NOT NULL,
    regime_code VARCHAR(32) NOT NULL,
    fiscal_year_start_month SMALLINT NOT NULL DEFAULT 1,
    functional_currency VARCHAR(8) NOT NULL DEFAULT 'VND',
    activated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS accounting_periods (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    period_code VARCHAR(16) NOT NULL,
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    is_closed BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (company_id, period_code)
);

CREATE TABLE IF NOT EXISTS chart_of_accounts (
    account_code VARCHAR(32) PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    name_vi VARCHAR(255) NOT NULL,
    normal_balance VARCHAR(8) NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE
);
