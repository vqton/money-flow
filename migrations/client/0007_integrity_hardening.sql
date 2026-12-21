-- Client Accounting Plane (PostgreSQL) — Wave 10.7 Integrity, Correction Linkage & Immutability

ALTER TABLE vouchers
    ADD COLUMN IF NOT EXISTS reversal_of_voucher_id BIGINT NULL REFERENCES vouchers(id),
    ADD COLUMN IF NOT EXISTS correction_type VARCHAR(24) NULL;

CREATE UNIQUE INDEX IF NOT EXISTS uq_vouchers_full_reversal
    ON vouchers (company_id, reversal_of_voucher_id)
    WHERE correction_type = 'FULL_REVERSAL';

CREATE INDEX IF NOT EXISTS idx_vouchers_company_period_status
    ON vouchers (company_id, period_code, status);

CREATE INDEX IF NOT EXISTS idx_voucher_lines_company_voucher
    ON voucher_lines (company_id, voucher_id);

CREATE INDEX IF NOT EXISTS idx_audit_logs_company_created
    ON audit_logs (company_id, created_at);

-- Check constraints for accounting integrity
ALTER TABLE accounting_periods
    ADD CONSTRAINT chk_periods_date_order CHECK (start_date <= end_date);

ALTER TABLE chart_of_accounts
    ADD CONSTRAINT chk_coa_normal_balance CHECK (normal_balance IN ('DEBIT', 'CREDIT'));

ALTER TABLE vouchers
    ADD CONSTRAINT chk_vouchers_status CHECK (status IN ('POSTED', 'REVERSED', 'VOIDED')),
    ADD CONSTRAINT chk_vouchers_correction_type CHECK (correction_type IS NULL OR correction_type IN ('FULL_REVERSAL', 'ADJUSTMENT'));

ALTER TABLE voucher_lines
    ADD CONSTRAINT chk_voucher_lines_non_negative CHECK (debit >= 0 AND credit >= 0 AND NOT (debit > 0 AND credit > 0));

ALTER TABLE inventory_balances
    ADD CONSTRAINT chk_inventory_non_negative CHECK (qty_on_hand >= 0 AND total_value >= 0);

ALTER TABLE inventory_movements
    ADD CONSTRAINT chk_inventory_movements_qty CHECK (qty > 0);

-- Append-only audit_logs trigger
CREATE OR REPLACE FUNCTION fn_deny_audit_log_mutation()
RETURNS TRIGGER AS $$
BEGIN
    RAISE EXCEPTION 'audit_logs is append-only; UPDATE and DELETE are prohibited';
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trg_audit_logs_immutable ON audit_logs;
CREATE TRIGGER trg_audit_logs_immutable
    BEFORE UPDATE OR DELETE ON audit_logs
    FOR EACH ROW
    EXECUTE FUNCTION fn_deny_audit_log_mutation();

-- Immutable voucher_lines trigger
CREATE OR REPLACE FUNCTION fn_deny_voucher_line_mutation()
RETURNS TRIGGER AS $$
BEGIN
    RAISE EXCEPTION 'voucher_lines are immutable once posted; UPDATE and DELETE are prohibited';
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trg_voucher_lines_immutable ON voucher_lines;
CREATE TRIGGER trg_voucher_lines_immutable
    BEFORE UPDATE OR DELETE ON voucher_lines
    FOR EACH ROW
    EXECUTE FUNCTION fn_deny_voucher_line_mutation();

-- Vouchers immutability trigger:
-- 1. DELETE is always prohibited.
-- 2. UPDATE is prohibited except transitioning POSTED -> REVERSED when a linked FULL_REVERSAL POSTED voucher already exists.
CREATE OR REPLACE FUNCTION fn_enforce_voucher_immutability()
RETURNS TRIGGER AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        RAISE EXCEPTION 'vouchers cannot be physically deleted';
    END IF;

    IF OLD.status = 'POSTED'
       AND NEW.status = 'REVERSED'
       AND NEW.id = OLD.id
       AND NEW.company_id = OLD.company_id
       AND NEW.voucher_number = OLD.voucher_number
       AND NEW.posting_date = OLD.posting_date
       AND NEW.period_code = OLD.period_code
       AND NEW.description = OLD.description
       AND NEW.idempotency_key = OLD.idempotency_key
       AND NEW.created_by = OLD.created_by
       AND NEW.created_at = OLD.created_at
       AND NEW.reversal_of_voucher_id IS NOT DISTINCT FROM OLD.reversal_of_voucher_id
       AND NEW.correction_type IS NOT DISTINCT FROM OLD.correction_type
       AND EXISTS (
           SELECT 1 FROM vouchers r
           WHERE r.company_id = NEW.company_id
             AND r.reversal_of_voucher_id = NEW.id
             AND r.correction_type = 'FULL_REVERSAL'
             AND r.status = 'POSTED'
       )
    THEN
        RETURN NEW;
    END IF;

    RAISE EXCEPTION 'posted or reversed vouchers are immutable; authorized reversal requires a linked FULL_REVERSAL voucher';
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trg_vouchers_immutable ON vouchers;
CREATE TRIGGER trg_vouchers_immutable
    BEFORE UPDATE OR DELETE ON vouchers
    FOR EACH ROW
    EXECUTE FUNCTION fn_enforce_voucher_immutability();
