-- Control Plane: Role-Based Access Control (RBAC) & Persistent Firm Settings

ALTER TABLE provider_users
    ADD COLUMN IF NOT EXISTS role VARCHAR(32) NOT NULL DEFAULT 'ADMIN';

ALTER TABLE provider_users
    DROP CONSTRAINT IF EXISTS chk_provider_users_role;

ALTER TABLE provider_users
    ADD CONSTRAINT chk_provider_users_role
    CHECK (role IN ('ADMIN', 'CHIEF_ACCOUNTANT', 'ACCOUNTANT'));

CREATE TABLE IF NOT EXISTS firm_settings (
    id SMALLINT PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    firm_name VARCHAR(255) NOT NULL DEFAULT 'Văn phòng Dịch vụ Kế toán',
    backup_dir VARCHAR(500) NOT NULL DEFAULT './backups',
    default_regime VARCHAR(32) NOT NULL DEFAULT 'TT99_2025',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO firm_settings (id) VALUES (1) ON CONFLICT (id) DO NOTHING;
