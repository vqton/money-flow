-- Core DBA & Audit Hardening:
-- 1. Index on voucher_lines(company_id, voucher_id) for list_vouchers & trial_balance.
-- 2. Immutability triggers on audit_logs.

CREATE INDEX IF NOT EXISTS idx_voucher_lines_company_voucher
    ON voucher_lines(company_id, voucher_id);

CREATE TRIGGER IF NOT EXISTS trg_audit_logs_no_update
BEFORE UPDATE ON audit_logs
BEGIN
    SELECT RAISE(ABORT, 'audit_logs is immutable');
END;

CREATE TRIGGER IF NOT EXISTS trg_audit_logs_no_delete
BEFORE DELETE ON audit_logs
BEGIN
    SELECT RAISE(ABORT, 'audit_logs is immutable');
END;
