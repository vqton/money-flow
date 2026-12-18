-- Firm Control Plane (PostgreSQL) — Provider Sessions

CREATE TABLE IF NOT EXISTS provider_sessions (
    token VARCHAR(64) PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES provider_users(id) ON DELETE CASCADE,
    active_company_id VARCHAR(20) NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
