# Data Model: 009-receipt-idempotency-voucher-pagination-env

## Client Plane Migration (`migrations/client/0019_receipt_idempotency.sql`)

```sql
ALTER TABLE inventory_movements
    ADD COLUMN IF NOT EXISTS idempotency_key VARCHAR(128) NULL;

CREATE UNIQUE INDEX IF NOT EXISTS idx_inv_movements_idem
    ON inventory_movements (company_id, idempotency_key)
    WHERE idempotency_key IS NOT NULL;
```
