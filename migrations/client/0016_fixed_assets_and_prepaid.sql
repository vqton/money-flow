-- Chặn 2B: Fixed Assets (211/214) & Prepaid Expenses (242)

CREATE TABLE IF NOT EXISTS fixed_assets (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    code VARCHAR(32) NOT NULL,
    name VARCHAR(255) NOT NULL,
    asset_account VARCHAR(32) NOT NULL DEFAULT '211',
    accum_account VARCHAR(32) NOT NULL DEFAULT '214',
    expense_account VARCHAR(32) NOT NULL DEFAULT '642',
    original_cost NUMERIC(18,4) NOT NULL CHECK (original_cost > 0),
    accumulated_depreciation NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (accumulated_depreciation >= 0),
    remaining_nbv NUMERIC(18,4) GENERATED ALWAYS AS (original_cost - accumulated_depreciation) STORED,
    useful_life_months INT NOT NULL CHECK (useful_life_months > 0),
    start_date DATE NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    CHECK (accumulated_depreciation <= original_cost),
    UNIQUE (company_id, code)
);

CREATE TABLE IF NOT EXISTS asset_depreciation_runs (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    period_code VARCHAR(16) NOT NULL,
    voucher_id BIGINT NULL REFERENCES vouchers(id),
    total_amount NUMERIC(18,4) NOT NULL CHECK (total_amount >= 0),
    idempotency_key VARCHAR(128) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (company_id, period_code)
);

CREATE TABLE IF NOT EXISTS prepaid_expenses (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    code VARCHAR(32) NOT NULL,
    name VARCHAR(255) NOT NULL,
    prepaid_account VARCHAR(32) NOT NULL DEFAULT '242',
    expense_account VARCHAR(32) NOT NULL DEFAULT '642',
    total_amount NUMERIC(18,4) NOT NULL CHECK (total_amount > 0),
    amortized_amount NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (amortized_amount >= 0),
    remaining_amount NUMERIC(18,4) GENERATED ALWAYS AS (total_amount - amortized_amount) STORED,
    useful_life_months INT NOT NULL CHECK (useful_life_months > 0),
    start_date DATE NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    CHECK (amortized_amount <= total_amount),
    UNIQUE (company_id, code)
);

CREATE TABLE IF NOT EXISTS prepaid_amortization_runs (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    period_code VARCHAR(16) NOT NULL,
    voucher_id BIGINT NULL REFERENCES vouchers(id),
    total_amount NUMERIC(18,4) NOT NULL CHECK (total_amount >= 0),
    idempotency_key VARCHAR(128) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (company_id, period_code)
);

CREATE OR REPLACE FUNCTION fn_deny_run_mutation()
RETURNS TRIGGER AS $$
BEGIN
    RAISE EXCEPTION 'Run history table % is append-only; UPDATE and DELETE are prohibited', TG_TABLE_NAME;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trg_asset_dep_runs_immutable ON asset_depreciation_runs;
CREATE TRIGGER trg_asset_dep_runs_immutable
    BEFORE UPDATE OR DELETE ON asset_depreciation_runs
    FOR EACH ROW EXECUTE FUNCTION fn_deny_run_mutation();

DROP TRIGGER IF EXISTS trg_prepaid_amort_runs_immutable ON prepaid_amortization_runs;
CREATE TRIGGER trg_prepaid_amort_runs_immutable
    BEFORE UPDATE OR DELETE ON prepaid_amortization_runs
    FOR EACH ROW EXECUTE FUNCTION fn_deny_run_mutation();
