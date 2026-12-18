-- Client Accounting Plane (MariaDB) — Document Metadata Registry

CREATE TABLE IF NOT EXISTS documents (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    doc_type VARCHAR(32) NOT NULL,
    file_name VARCHAR(255) NOT NULL,
    sha256_hex VARCHAR(64) NOT NULL,
    linked_voucher_id BIGINT NULL,
    uploaded_by BIGINT NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_documents_company_id (company_id, id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
