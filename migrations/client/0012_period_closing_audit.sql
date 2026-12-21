-- Client Accounting Plane (PostgreSQL) — Wave 10.12 Period Closing Audit & Snapshot

ALTER TABLE accounting_periods
    ADD COLUMN IF NOT EXISTS closed_at TIMESTAMPTZ NULL,
    ADD COLUMN IF NOT EXISTS closed_by BIGINT NULL,
    ADD COLUMN IF NOT EXISTS closing_snapshot JSONB NULL;
