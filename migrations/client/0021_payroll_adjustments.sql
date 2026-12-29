-- Client DB: Non-destructive payroll adjustment runs (preserving immutable payroll_runs)

CREATE TABLE IF NOT EXISTS payroll_adjustments (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(13) NOT NULL,
    period_code VARCHAR(7) NOT NULL,
    reference_period_code VARCHAR(7) NOT NULL,
    voucher_id BIGINT NOT NULL REFERENCES vouchers(id),
    delta_gross NUMERIC(18,4) NOT NULL DEFAULT 0,
    delta_employer_ins NUMERIC(18,4) NOT NULL DEFAULT 0,
    delta_employee_ins NUMERIC(18,4) NOT NULL DEFAULT 0,
    delta_pit NUMERIC(18,4) NOT NULL DEFAULT 0,
    delta_net NUMERIC(18,4) NOT NULL DEFAULT 0,
    expense_account_code VARCHAR(20) NOT NULL DEFAULT '642',
    insurance_account_code VARCHAR(20) NOT NULL DEFAULT '3383',
    reason VARCHAR(255) NOT NULL,
    idempotency_key VARCHAR(128) NOT NULL,
    created_by BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (company_id, idempotency_key)
);

CREATE INDEX IF NOT EXISTS idx_payroll_adjustments_company_period
    ON payroll_adjustments (company_id, period_code, id DESC);
