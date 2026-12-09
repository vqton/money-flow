-- DB-level immutability & period-lock triggers for posted/voided vouchers (Phase 1 Ledger Integrity).

-- 1. voucher_lines belonging to a POSTED or VOIDED voucher are immutable.
CREATE TRIGGER IF NOT EXISTS trg_voucher_lines_no_update_posted BEFORE UPDATE ON voucher_lines
WHEN EXISTS (
    SELECT 1 FROM vouchers v
    WHERE v.id = OLD.voucher_id AND v.status IN ('POSTED', 'VOIDED')
)
BEGIN
    SELECT RAISE(ABORT, 'voucher_lines of POSTED or VOIDED voucher are immutable');
END;

-- 2. VOIDED vouchers are terminal and completely immutable.
CREATE TRIGGER IF NOT EXISTS trg_vouchers_no_update_voided BEFORE UPDATE ON vouchers
WHEN OLD.status = 'VOIDED'
BEGIN
    SELECT RAISE(ABORT, 'VOIDED vouchers are immutable');
END;

-- 3. POSTED vouchers can only transition to VOIDED without mutating core accounting fields.
CREATE TRIGGER IF NOT EXISTS trg_vouchers_posted_only_void BEFORE UPDATE ON vouchers
WHEN OLD.status = 'POSTED' AND (
    NEW.status != 'VOIDED'
    OR NEW.company_id != OLD.company_id
    OR NEW.voucher_type != OLD.voucher_type
    OR IFNULL(NEW.voucher_number, '') != IFNULL(OLD.voucher_number, '')
    OR NEW.period_year != OLD.period_year
    OR NEW.period_month != OLD.period_month
    OR NEW.posting_date != OLD.posting_date
    OR NEW.description != OLD.description
    OR NEW.intercompany != OLD.intercompany
    OR NEW.maker_id != OLD.maker_id
    OR NEW.created_at != OLD.created_at
    OR IFNULL(NEW.posted_at, '') != IFNULL(OLD.posted_at, '')
)
BEGIN
    SELECT RAISE(ABORT, 'POSTED vouchers can only transition to VOIDED');
END;

-- 4. Period lock: cannot insert POSTED/VOIDED voucher into a closed accounting period.
CREATE TRIGGER IF NOT EXISTS trg_vouchers_period_lock_insert BEFORE INSERT ON vouchers
WHEN NEW.status IN ('POSTED', 'VOIDED') AND EXISTS (
    SELECT 1 FROM accounting_periods p
    WHERE p.company_id = NEW.company_id
      AND p.year = NEW.period_year
      AND p.month = NEW.period_month
      AND p.is_closed = 1
)
BEGIN
    SELECT RAISE(ABORT, 'PERIOD_CLOSED: cannot post into closed accounting period');
END;

-- 5. Period lock: cannot post or void a voucher in a closed accounting period.
CREATE TRIGGER IF NOT EXISTS trg_vouchers_period_lock_update BEFORE UPDATE ON vouchers
WHEN NEW.status IN ('POSTED', 'VOIDED') AND EXISTS (
    SELECT 1 FROM accounting_periods p
    WHERE p.company_id = NEW.company_id
      AND p.year = NEW.period_year
      AND p.month = NEW.period_month
      AND p.is_closed = 1
)
BEGIN
    SELECT RAISE(ABORT, 'PERIOD_CLOSED: cannot post or void in closed accounting period');
END;
