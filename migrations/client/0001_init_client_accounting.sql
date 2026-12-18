-- Client Accounting Plane (MariaDB) — Initial Schema
-- Every business table retains company_id (MST) as a second isolation layer.

CREATE TABLE IF NOT EXISTS company_profile (
    company_id VARCHAR(20) PRIMARY KEY,
    legal_name VARCHAR(255) NOT NULL,
    regime_code VARCHAR(32) NOT NULL,
    fiscal_year_start_month TINYINT NOT NULL DEFAULT 1,
    functional_currency VARCHAR(8) NOT NULL DEFAULT 'VND',
    activated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS accounting_periods (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    period_code VARCHAR(16) NOT NULL,
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    is_closed BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE KEY uq_period_company_code (company_id, period_code)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS chart_of_accounts (
    account_code VARCHAR(32) PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    name_vi VARCHAR(255) NOT NULL,
    normal_balance VARCHAR(8) NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
