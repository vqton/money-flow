-- Client Accounting Plane (PostgreSQL) — 011 Ledger Completeness & Multi-Currency Settlement FX

-- 1. Link construction/service project_costs to GL vouchers for atomic contra reversal
ALTER TABLE project_costs
    ADD COLUMN IF NOT EXISTS voucher_id BIGINT NULL REFERENCES vouchers(id);

CREATE INDEX IF NOT EXISTS idx_project_costs_company_voucher
    ON project_costs (company_id, voucher_id)
    WHERE voucher_id IS NOT NULL;

-- 2. Fixed Asset Disposal / Liquidation (Nhượng bán / Thanh lý TSCĐ)
ALTER TABLE fixed_assets
    ADD COLUMN IF NOT EXISTS disposed_at DATE NULL;

CREATE TABLE IF NOT EXISTS fixed_asset_disposals (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    asset_id BIGINT NOT NULL REFERENCES fixed_assets(id),
    disposal_date DATE NOT NULL,
    period_code VARCHAR(16) NOT NULL,
    reason TEXT NOT NULL,
    original_cost NUMERIC(18,4) NOT NULL CHECK (original_cost > 0),
    accumulated_depreciation NUMERIC(18,4) NOT NULL CHECK (accumulated_depreciation >= 0),
    net_book_value NUMERIC(18,4) NOT NULL CHECK (net_book_value >= 0),
    proceeds_amount NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (proceeds_amount >= 0),
    vat_rate NUMERIC(6,4) NOT NULL DEFAULT 0.0000 CHECK (vat_rate >= 0),
    vat_amount NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (vat_amount >= 0),
    settlement_account VARCHAR(32) NULL,
    voucher_id BIGINT NOT NULL REFERENCES vouchers(id),
    idempotency_key VARCHAR(128) NOT NULL,
    created_by BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (company_id, asset_id),
    UNIQUE (company_id, idempotency_key)
);

-- 3. Multi-currency AR/AP subledger & realized FX gain/loss on clearing allocations
ALTER TABLE ar_ap_ledger
    ADD COLUMN IF NOT EXISTS currency_code VARCHAR(8) NOT NULL DEFAULT 'VND',
    ADD COLUMN IF NOT EXISTS foreign_amount NUMERIC(18,4) NULL,
    ADD COLUMN IF NOT EXISTS exchange_rate NUMERIC(18,6) NOT NULL DEFAULT 1.000000;

ALTER TABLE ar_ap_ledger
    DROP CONSTRAINT IF EXISTS chk_ar_ap_foreign_amount_positive,
    ADD CONSTRAINT chk_ar_ap_foreign_amount_positive
        CHECK (foreign_amount IS NULL OR foreign_amount > 0),
    DROP CONSTRAINT IF EXISTS chk_ar_ap_exchange_rate_positive,
    ADD CONSTRAINT chk_ar_ap_exchange_rate_positive
        CHECK (exchange_rate > 0);

ALTER TABLE ar_ap_allocations
    ADD COLUMN IF NOT EXISTS foreign_amount NUMERIC(18,4) NULL,
    ADD COLUMN IF NOT EXISTS realized_fx_diff NUMERIC(18,4) NOT NULL DEFAULT 0.0000;

ALTER TABLE ar_ap_allocations
    DROP CONSTRAINT IF EXISTS chk_ar_ap_alloc_foreign_positive,
    ADD CONSTRAINT chk_ar_ap_alloc_foreign_positive
        CHECK (foreign_amount IS NULL OR foreign_amount > 0);
