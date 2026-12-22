-- Client Accounting Plane (PostgreSQL) — Wave 10.14 Period Reopen & Fiscal Year Lock

ALTER TABLE accounting_periods
    ADD COLUMN IF NOT EXISTS is_year_closed BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS reopened_at TIMESTAMPTZ NULL,
    ADD COLUMN IF NOT EXISTS reopened_by BIGINT NULL,
    ADD COLUMN IF NOT EXISTS reopen_reason VARCHAR(500) NULL;
