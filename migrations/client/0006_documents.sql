-- Client Accounting Plane (PostgreSQL) — Document Metadata Registry

CREATE TABLE IF NOT EXISTS documents (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    doc_type VARCHAR(32) NOT NULL,
    file_name VARCHAR(255) NOT NULL,
    sha256_hex VARCHAR(64) NOT NULL,
    linked_voucher_id BIGINT NULL,
    uploaded_by BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_documents_company_id ON documents (company_id, id);
