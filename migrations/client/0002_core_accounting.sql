-- Client Accounting Plane (PostgreSQL) — Core Accounting (Vouchers, GL Lines, Audit Logs)

CREATE TABLE IF NOT EXISTS vouchers (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    voucher_number VARCHAR(32) NOT NULL,
    posting_date DATE NOT NULL,
    period_code VARCHAR(16) NOT NULL,
    description VARCHAR(500) NOT NULL,
    status VARCHAR(16) NOT NULL DEFAULT 'POSTED',
    idempotency_key VARCHAR(64) NOT NULL,
    created_by BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    voided_by BIGINT NULL,
    voided_at TIMESTAMPTZ NULL,
    void_reason VARCHAR(500) NULL,
    UNIQUE (company_id, voucher_number),
    UNIQUE (company_id, idempotency_key)
);

CREATE TABLE IF NOT EXISTS voucher_lines (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    voucher_id BIGINT NOT NULL REFERENCES vouchers(id),
    company_id VARCHAR(20) NOT NULL,
    line_no INT NOT NULL,
    account_code VARCHAR(32) NOT NULL,
    debit NUMERIC(18,4) NOT NULL DEFAULT 0.0000,
    credit NUMERIC(18,4) NOT NULL DEFAULT 0.0000
);

CREATE TABLE IF NOT EXISTS audit_logs (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    actor_user_id BIGINT NOT NULL,
    action VARCHAR(64) NOT NULL,
    entity_type VARCHAR(64) NOT NULL,
    entity_id VARCHAR(64) NOT NULL,
    details JSONB NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
