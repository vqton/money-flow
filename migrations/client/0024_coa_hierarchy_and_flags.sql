-- Client Accounting Plane (PostgreSQL) — 020 Full Statutory Chart of Accounts & Hierarchy

ALTER TABLE chart_of_accounts
    DROP CONSTRAINT IF EXISTS chk_coa_normal_balance,
    ADD CONSTRAINT chk_coa_normal_balance CHECK (normal_balance IN ('DEBIT', 'CREDIT', 'BOTH')),
    ADD COLUMN IF NOT EXISTS name_en VARCHAR(255) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS parent_code VARCHAR(32) NULL,
    ADD COLUMN IF NOT EXISTS account_level SMALLINT NOT NULL DEFAULT 1,
    ADD COLUMN IF NOT EXISTS is_detail BOOLEAN NOT NULL DEFAULT TRUE,
    ADD COLUMN IF NOT EXISTS is_debt_account BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS is_fx_tracked BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS is_system BOOLEAN NOT NULL DEFAULT FALSE;

CREATE INDEX IF NOT EXISTS idx_coa_company_parent
    ON chart_of_accounts (company_id, parent_code);
