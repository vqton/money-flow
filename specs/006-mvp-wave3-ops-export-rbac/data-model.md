# Data Model: MVP Wave 3

## Control Plane Migration (`migrations/control/0003_rbac_and_firm_settings.sql`)

1. **`provider_users` extension:**
   - `role VARCHAR(32) NOT NULL DEFAULT 'ADMIN'`
   - `CHECK (role IN ('ADMIN', 'CHIEF_ACCOUNTANT', 'ACCOUNTANT'))`

2. **`firm_settings` table:**
   - `id SMALLINT PRIMARY KEY DEFAULT 1 CHECK (id = 1)`
   - `firm_name VARCHAR(255) NOT NULL`
   - `backup_dir VARCHAR(500) NOT NULL`
   - `default_regime VARCHAR(32) NOT NULL DEFAULT 'TT99_2025'`
   - `updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()`

## Client Plane Migration (`migrations/client/0018_document_storage.sql`)

1. **`documents` extension:**
   - `storage_key VARCHAR(255) NULL` (relative `{company_id}/{uuid}`)
   - `content_type VARCHAR(128) NULL`
   - `byte_size BIGINT NULL`
