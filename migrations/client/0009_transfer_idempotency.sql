-- Client Accounting Plane (PostgreSQL) — Wave 10.10 Transfer Idempotency Index

CREATE UNIQUE INDEX IF NOT EXISTS uq_inventory_movements_transfer_idem
    ON inventory_movements (company_id, source_ref)
    WHERE movement_type = 'TRANSFER_OUT' AND source_ref IS NOT NULL;
