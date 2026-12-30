-- Client Accounting Plane (PostgreSQL) — 019 Opening Balance & Subledger Cutover Core

CREATE TABLE IF NOT EXISTS opening_ar_ap_items (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    voucher_id BIGINT NOT NULL REFERENCES vouchers(id),
    partner_type VARCHAR(16) NOT NULL CHECK (partner_type IN ('CUSTOMER', 'SUPPLIER')),
    partner_id BIGINT NOT NULL,
    account_code VARCHAR(32) NOT NULL,
    reference_no VARCHAR(64) NOT NULL DEFAULT '',
    currency_code VARCHAR(8) NOT NULL DEFAULT 'VND',
    exchange_rate NUMERIC(18,6) NOT NULL DEFAULT 1.000000 CHECK (exchange_rate > 0),
    foreign_amount NUMERIC(18,4) NULL,
    debit NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (debit >= 0),
    credit NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (credit >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (NOT (debit > 0 AND credit > 0))
);

CREATE INDEX IF NOT EXISTS idx_opening_ar_ap_company_voucher
    ON opening_ar_ap_items (company_id, voucher_id);

CREATE TABLE IF NOT EXISTS opening_inventory_items (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    voucher_id BIGINT NOT NULL REFERENCES vouchers(id),
    warehouse_id BIGINT NOT NULL,
    item_id BIGINT NOT NULL,
    account_code VARCHAR(32) NOT NULL,
    qty_on_hand NUMERIC(18,4) NOT NULL CHECK (qty_on_hand >= 0),
    total_value NUMERIC(18,4) NOT NULL CHECK (total_value >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_opening_inventory_company_voucher
    ON opening_inventory_items (company_id, voucher_id);
