-- Client Accounting Plane (MariaDB) — Core Accounting (Vouchers, GL Lines, Audit Logs)

CREATE TABLE IF NOT EXISTS vouchers (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    voucher_number VARCHAR(32) NOT NULL,
    posting_date DATE NOT NULL,
    period_code VARCHAR(16) NOT NULL,
    description VARCHAR(500) NOT NULL,
    status VARCHAR(16) NOT NULL DEFAULT 'POSTED',
    idempotency_key VARCHAR(64) NOT NULL,
    created_by BIGINT NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    voided_by BIGINT NULL,
    voided_at TIMESTAMP NULL,
    void_reason VARCHAR(500) NULL,
    UNIQUE KEY uq_voucher_number (company_id, voucher_number),
    UNIQUE KEY uq_voucher_idempotency (company_id, idempotency_key)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS voucher_lines (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    voucher_id BIGINT NOT NULL,
    company_id VARCHAR(20) NOT NULL,
    line_no INT NOT NULL,
    account_code VARCHAR(32) NOT NULL,
    debit DECIMAL(18,4) NOT NULL DEFAULT 0.0000,
    credit DECIMAL(18,4) NOT NULL DEFAULT 0.0000,
    CONSTRAINT fk_lines_voucher FOREIGN KEY (voucher_id) REFERENCES vouchers(id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS audit_logs (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    actor_user_id BIGINT NOT NULL,
    action VARCHAR(64) NOT NULL,
    entity_type VARCHAR(64) NOT NULL,
    entity_id VARCHAR(64) NOT NULL,
    details JSON NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
