-- Per-client schema metadata & restore_epoch (SPEC-FND-001, SPEC-FND-004).
CREATE TABLE IF NOT EXISTS schema_metadata (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    restore_epoch INTEGER NOT NULL DEFAULT 1
);
INSERT OR IGNORE INTO schema_metadata (id, restore_epoch) VALUES (1, 1);
