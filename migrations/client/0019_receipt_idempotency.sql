-- Client Plane: Idempotency key for inventory_movements (POST /api/v1/trading/receipts)

ALTER TABLE inventory_movements
    ADD COLUMN IF NOT EXISTS idempotency_key VARCHAR(128) NULL;

CREATE UNIQUE INDEX IF NOT EXISTS idx_inv_movements_idem
    ON inventory_movements (company_id, idempotency_key)
    WHERE idempotency_key IS NOT NULL;
