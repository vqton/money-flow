-- Client Accounting Plane (PostgreSQL) — Wave 10.16 Invoice-level AR/AP Allocations

CREATE TABLE IF NOT EXISTS ar_ap_allocations (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    partner_type VARCHAR(16) NOT NULL CHECK (partner_type IN ('CUSTOMER', 'SUPPLIER')),
    partner_id BIGINT NOT NULL,
    invoice_voucher_id BIGINT NOT NULL REFERENCES vouchers(id),
    settlement_voucher_id BIGINT NOT NULL REFERENCES vouchers(id),
    amount NUMERIC(18,4) NOT NULL CHECK (amount > 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (company_id, invoice_voucher_id, settlement_voucher_id)
);

CREATE INDEX IF NOT EXISTS idx_ar_ap_alloc_invoice
    ON ar_ap_allocations (company_id, invoice_voucher_id);

CREATE OR REPLACE FUNCTION fn_deny_ar_ap_allocation_mutation()
RETURNS TRIGGER AS $$
BEGIN
    RAISE EXCEPTION 'ar_ap_allocations is append-only; UPDATE and DELETE are prohibited';
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trg_ar_ap_allocations_immutable ON ar_ap_allocations;
CREATE TRIGGER trg_ar_ap_allocations_immutable
    BEFORE UPDATE OR DELETE ON ar_ap_allocations
    FOR EACH ROW
    EXECUTE FUNCTION fn_deny_ar_ap_allocation_mutation();
