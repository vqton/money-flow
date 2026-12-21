-- Client Accounting Plane (PostgreSQL) — Wave 10.9 Trading-to-GL & AR/AP Subledger Links

ALTER TABLE inventory_movements
    ADD COLUMN IF NOT EXISTS voucher_id BIGINT NULL REFERENCES vouchers(id),
    ADD COLUMN IF NOT EXISTS source_ref VARCHAR(64) NULL;

CREATE INDEX IF NOT EXISTS idx_inventory_movements_company_voucher
    ON inventory_movements (company_id, voucher_id)
    WHERE voucher_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_ar_ap_ledger_company_partner
    ON ar_ap_ledger (company_id, partner_type, partner_id);

ALTER TABLE ar_ap_ledger
    ADD CONSTRAINT chk_ar_ap_partner_type CHECK (partner_type IN ('CUSTOMER', 'SUPPLIER')),
    ADD CONSTRAINT chk_ar_ap_direction CHECK (direction IN ('INCREASE', 'DECREASE')),
    ADD CONSTRAINT chk_ar_ap_amount_positive CHECK (amount > 0);
