-- Standalone AR/AP debt clearing runs (idempotency + audit linkage for Cấn trừ công nợ)
CREATE TABLE IF NOT EXISTS ar_ap_clearing_runs (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    idempotency_key VARCHAR(64) NOT NULL,
    partner_type VARCHAR(16) NOT NULL CHECK (partner_type IN ('CUSTOMER', 'SUPPLIER')),
    partner_id BIGINT NOT NULL,
    clearing_date DATE NOT NULL,
    currency_code VARCHAR(8) NOT NULL,
    total_cleared_vnd NUMERIC(18,4) NOT NULL CHECK (total_cleared_vnd > 0),
    fx_gain_515 NUMERIC(18,4) NOT NULL DEFAULT 0.0000,
    fx_loss_635 NUMERIC(18,4) NOT NULL DEFAULT 0.0000,
    fx_voucher_id BIGINT NULL REFERENCES vouchers(id),
    payload_hash VARCHAR(64) NOT NULL,
    created_by BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (company_id, idempotency_key)
);

CREATE INDEX IF NOT EXISTS idx_ar_ap_clearing_runs_partner
    ON ar_ap_clearing_runs (company_id, partner_type, partner_id);
