-- Client Accounting Plane (PostgreSQL) — Wave 10.10.1 Purchase Return Receipt Linkage

ALTER TABLE inventory_movements
    ADD COLUMN IF NOT EXISTS original_movement_id BIGINT NULL REFERENCES inventory_movements(id);

CREATE INDEX IF NOT EXISTS idx_inventory_movements_orig_movement
    ON inventory_movements (company_id, original_movement_id)
    WHERE original_movement_id IS NOT NULL;
