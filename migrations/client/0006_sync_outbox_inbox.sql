-- Offline sync inbox, draft versions, outbox, checkpoints, and draft-safe voucher_lines delete trigger (SPEC-SYNC-001).
DROP TRIGGER IF EXISTS trg_voucher_lines_no_delete;
CREATE TRIGGER trg_voucher_lines_no_delete BEFORE DELETE ON voucher_lines
WHEN EXISTS (
    SELECT 1 FROM vouchers WHERE id = OLD.voucher_id AND status != 'DRAFT'
)
BEGIN
    SELECT RAISE(ABORT, 'voucher_lines are non-destructive');
END;

CREATE TABLE IF NOT EXISTS sync_inbox (
    command_uuid TEXT NOT NULL,
    company_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    actor_id TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    outcome_kind TEXT NOT NULL,
    outcome_json TEXT NOT NULL,
    server_seq INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    PRIMARY KEY (company_id, command_uuid)
);

CREATE INDEX IF NOT EXISTS idx_sync_inbox_company_seq
    ON sync_inbox(company_id, server_seq);

CREATE TABLE IF NOT EXISTS sync_draft_versions (
    company_id TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    version INTEGER NOT NULL,
    PRIMARY KEY (company_id, entity_id)
);

CREATE TABLE IF NOT EXISTS sync_outbox (
    command_uuid TEXT PRIMARY KEY NOT NULL,
    company_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    state TEXT NOT NULL,
    client_epoch INTEGER NOT NULL,
    attempt_count INTEGER NOT NULL DEFAULT 0,
    payload_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS sync_checkpoints (
    company_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    known_epoch INTEGER NOT NULL DEFAULT 1,
    last_server_seq INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (company_id, device_id)
);
