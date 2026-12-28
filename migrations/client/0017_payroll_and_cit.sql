-- Chặn 2C: Payroll & Social Insurance (334/338/3335), CIT Provision (8211/3334), FX Revaluation (413)

CREATE TABLE IF NOT EXISTS payroll_runs (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    period_code VARCHAR(16) NOT NULL,
    voucher_id BIGINT NOT NULL REFERENCES vouchers(id),
    idempotency_key VARCHAR(128) NOT NULL,
    total_gross NUMERIC(18,4) NOT NULL CHECK (total_gross >= 0),
    total_employer_ins NUMERIC(18,4) NOT NULL CHECK (total_employer_ins >= 0),
    total_employee_ins NUMERIC(18,4) NOT NULL CHECK (total_employee_ins >= 0),
    total_pit NUMERIC(18,4) NOT NULL CHECK (total_pit >= 0),
    total_net NUMERIC(18,4) NOT NULL CHECK (total_net >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (company_id, period_code)
);

CREATE TABLE IF NOT EXISTS payroll_lines (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    payroll_run_id BIGINT NOT NULL REFERENCES payroll_runs(id),
    company_id VARCHAR(20) NOT NULL,
    employee_id BIGINT NOT NULL REFERENCES employees(id),
    gross_salary NUMERIC(18,4) NOT NULL CHECK (gross_salary >= 0),
    employee_ins NUMERIC(18,4) NOT NULL CHECK (employee_ins >= 0),
    employer_ins NUMERIC(18,4) NOT NULL CHECK (employer_ins >= 0),
    pit_amount NUMERIC(18,4) NOT NULL CHECK (pit_amount >= 0),
    net_salary NUMERIC(18,4) NOT NULL CHECK (net_salary >= 0)
);

CREATE TABLE IF NOT EXISTS cit_provision_runs (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    period_code VARCHAR(16) NOT NULL,
    voucher_id BIGINT NULL REFERENCES vouchers(id),
    idempotency_key VARCHAR(128) NOT NULL,
    accounting_profit NUMERIC(18,4) NOT NULL,
    non_deductible_expenses NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (non_deductible_expenses >= 0),
    loss_carryforward NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (loss_carryforward >= 0),
    tax_rate NUMERIC(18,4) NOT NULL DEFAULT 0.2000 CHECK (tax_rate >= 0),
    cit_amount NUMERIC(18,4) NOT NULL CHECK (cit_amount >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (company_id, period_code)
);

CREATE TABLE IF NOT EXISTS fx_revaluation_runs (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    period_code VARCHAR(16) NOT NULL,
    voucher_id BIGINT NULL REFERENCES vouchers(id),
    idempotency_key VARCHAR(128) NOT NULL,
    currency_code VARCHAR(8) NOT NULL,
    closing_rate NUMERIC(18,4) NOT NULL CHECK (closing_rate > 0),
    net_fx_diff NUMERIC(18,4) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (company_id, period_code, currency_code)
);

DROP TRIGGER IF EXISTS trg_payroll_runs_immutable ON payroll_runs;
CREATE TRIGGER trg_payroll_runs_immutable
    BEFORE UPDATE OR DELETE ON payroll_runs
    FOR EACH ROW EXECUTE FUNCTION fn_deny_run_mutation();

DROP TRIGGER IF EXISTS trg_payroll_lines_immutable ON payroll_lines;
CREATE TRIGGER trg_payroll_lines_immutable
    BEFORE UPDATE OR DELETE ON payroll_lines
    FOR EACH ROW EXECUTE FUNCTION fn_deny_run_mutation();

DROP TRIGGER IF EXISTS trg_cit_runs_immutable ON cit_provision_runs;
CREATE TRIGGER trg_cit_runs_immutable
    BEFORE UPDATE OR DELETE ON cit_provision_runs
    FOR EACH ROW EXECUTE FUNCTION fn_deny_run_mutation();

DROP TRIGGER IF EXISTS trg_fx_runs_immutable ON fx_revaluation_runs;
CREATE TRIGGER trg_fx_runs_immutable
    BEFORE UPDATE OR DELETE ON fx_revaluation_runs
    FOR EACH ROW EXECUTE FUNCTION fn_deny_run_mutation();
