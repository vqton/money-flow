-- Client Plane: Document Binary Storage Metadata

ALTER TABLE documents
    ADD COLUMN IF NOT EXISTS storage_key VARCHAR(255) NULL,
    ADD COLUMN IF NOT EXISTS content_type VARCHAR(128) NULL,
    ADD COLUMN IF NOT EXISTS byte_size BIGINT NULL;
