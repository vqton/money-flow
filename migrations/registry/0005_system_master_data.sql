-- Layer 1: Built-in System Master Data (Immutable, Versioned, Idempotent)

CREATE TABLE IF NOT EXISTS system_master_datasets (
    category TEXT PRIMARY KEY NOT NULL,
    name_vi TEXT NOT NULL,
    version TEXT NOT NULL,
    ownership TEXT NOT NULL DEFAULT 'SYSTEM_IMMUTABLE',
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS system_master_items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    category TEXT NOT NULL REFERENCES system_master_datasets(category),
    code TEXT NOT NULL,
    name_vi TEXT NOT NULL,
    name_en TEXT NOT NULL,
    metadata_json TEXT NOT NULL DEFAULT '{}',
    is_active INTEGER NOT NULL DEFAULT 1,
    sort_order INTEGER NOT NULL DEFAULT 0,
    UNIQUE(category, code)
);

CREATE INDEX IF NOT EXISTS idx_system_master_items_category
    ON system_master_items(category, sort_order, code);

-- Immutability triggers: Layer 1 system definitions cannot be mutated at runtime.
CREATE TRIGGER IF NOT EXISTS trg_system_master_datasets_no_update
BEFORE UPDATE ON system_master_datasets
BEGIN
    SELECT RAISE(ABORT, 'system_master_datasets is immutable');
END;

CREATE TRIGGER IF NOT EXISTS trg_system_master_datasets_no_delete
BEFORE DELETE ON system_master_datasets
BEGIN
    SELECT RAISE(ABORT, 'system_master_datasets is immutable');
END;

CREATE TRIGGER IF NOT EXISTS trg_system_master_items_no_update
BEFORE UPDATE ON system_master_items
BEGIN
    SELECT RAISE(ABORT, 'system_master_items is immutable');
END;

CREATE TRIGGER IF NOT EXISTS trg_system_master_items_no_delete
BEFORE DELETE ON system_master_items
BEGIN
    SELECT RAISE(ABORT, 'system_master_items is immutable');
END;

-- Dataset metadata (idempotent)
INSERT OR IGNORE INTO system_master_datasets (category, name_vi, version, ownership, updated_at) VALUES
    ('ROLE', 'Vai trò Hệ thống', '1.0.0', 'SYSTEM_IMMUTABLE', '2026-12-16T00:00:00Z'),
    ('VOUCHER_TYPE', 'Loại Chứng từ Kế toán', '1.0.0', 'SYSTEM_IMMUTABLE', '2026-12-16T00:00:00Z'),
    ('CURRENCY', 'Đơn vị Tiền tệ', '1.0.0', 'SYSTEM_IMMUTABLE', '2026-12-16T00:00:00Z'),
    ('UOM', 'Đơn vị Tính chuẩn', '1.0.0', 'SYSTEM_IMMUTABLE', '2026-12-16T00:00:00Z'),
    ('PAYMENT_METHOD', 'Phương thức Thanh toán', '1.0.0', 'SYSTEM_IMMUTABLE', '2026-12-16T00:00:00Z'),
    ('WORKFLOW_STATUS', 'Trạng thái Quy trình', '1.0.0', 'SYSTEM_IMMUTABLE', '2026-12-16T00:00:00Z'),
    ('DOCUMENT_CATEGORY', 'Phân loại Tài liệu Đính kèm', '1.0.0', 'SYSTEM_IMMUTABLE', '2026-12-16T00:00:00Z');

-- 1. ROLE
INSERT OR IGNORE INTO system_master_items (category, code, name_vi, name_en, metadata_json, sort_order) VALUES
    ('ROLE', 'SystemAdmin', 'Quản trị Hệ thống', 'System Administrator', '{"scope":"PLATFORM"}', 1),
    ('ROLE', 'ChiefAccountant', 'Kế toán trưởng', 'Chief Accountant', '{"scope":"CLIENT"}', 2),
    ('ROLE', 'ClientAccountant', 'Kế toán viên', 'Client Accountant', '{"scope":"CLIENT"}', 3),
    ('ROLE', 'Auditor', 'Kiểm toán viên (Chỉ xem)', 'Auditor (Read-Only)', '{"scope":"CLIENT"}', 4);

-- 2. VOUCHER_TYPE
INSERT OR IGNORE INTO system_master_items (category, code, name_vi, name_en, metadata_json, sort_order) VALUES
    ('VOUCHER_TYPE', 'PT', 'Phiếu Thu', 'Cash Receipt', '{}', 1),
    ('VOUCHER_TYPE', 'PC', 'Phiếu Chi', 'Cash Payment', '{}', 2),
    ('VOUCHER_TYPE', 'BC', 'Báo Có Ngân hàng', 'Bank Credit', '{}', 3),
    ('VOUCHER_TYPE', 'BN', 'Báo Nợ Ngân hàng', 'Bank Debit', '{}', 4),
    ('VOUCHER_TYPE', 'PKT', 'Phiếu Kế toán (Chứng từ chung)', 'General Journal Voucher', '{}', 5),
    ('VOUCHER_TYPE', 'PN', 'Phiếu Nhập kho', 'Inventory Receipt', '{}', 6),
    ('VOUCHER_TYPE', 'PX', 'Phiếu Xuất kho', 'Inventory Issue', '{}', 7),
    ('VOUCHER_TYPE', 'HD', 'Hóa đơn', 'Invoice', '{}', 8);

-- 3. CURRENCY
INSERT OR IGNORE INTO system_master_items (category, code, name_vi, name_en, metadata_json, sort_order) VALUES
    ('CURRENCY', 'VND', 'Đồng Việt Nam', 'Vietnamese Dong', '{"symbol":"₫","precision":0}', 1),
    ('CURRENCY', 'USD', 'Đô la Mỹ', 'US Dollar', '{"symbol":"$","precision":2}', 2),
    ('CURRENCY', 'EUR', 'Euro', 'Euro', '{"symbol":"€","precision":2}', 3),
    ('CURRENCY', 'JPY', 'Yên Nhật', 'Japanese Yen', '{"symbol":"¥","precision":0}', 4),
    ('CURRENCY', 'CNY', 'Nhân dân tệ', 'Chinese Yuan', '{"symbol":"¥","precision":2}', 5),
    ('CURRENCY', 'SGD', 'Đô la Singapore', 'Singapore Dollar', '{"symbol":"S$","precision":2}', 6);

-- 4. UOM
INSERT OR IGNORE INTO system_master_items (category, code, name_vi, name_en, metadata_json, sort_order) VALUES
    ('UOM', 'CAI', 'Cái', 'Piece', '{}', 1),
    ('UOM', 'HOP', 'Hộp', 'Box', '{}', 2),
    ('UOM', 'THUNG', 'Thùng', 'Carton', '{}', 3),
    ('UOM', 'BO', 'Bộ', 'Set', '{}', 4),
    ('UOM', 'GOI', 'Gói', 'Package', '{}', 5),
    ('UOM', 'KG', 'Kilôgam', 'Kilogram', '{}', 6),
    ('UOM', 'GAM', 'Gam', 'Gram', '{}', 7),
    ('UOM', 'TAN', 'Tấn', 'Ton', '{}', 8),
    ('UOM', 'LIT', 'Lít', 'Liter', '{}', 9),
    ('UOM', 'ML', 'Mililít', 'Milliliter', '{}', 10),
    ('UOM', 'MET', 'Mét', 'Meter', '{}', 11),
    ('UOM', 'M2', 'Mét vuông', 'Square Meter', '{}', 12),
    ('UOM', 'M3', 'Mét khối', 'Cubic Meter', '{}', 13);

-- 5. PAYMENT_METHOD
INSERT OR IGNORE INTO system_master_items (category, code, name_vi, name_en, metadata_json, sort_order) VALUES
    ('PAYMENT_METHOD', 'CASH', 'Tiền mặt', 'Cash', '{}', 1),
    ('PAYMENT_METHOD', 'BANK_TRANSFER', 'Chuyển khoản ngân hàng', 'Bank Transfer', '{}', 2),
    ('PAYMENT_METHOD', 'CARD', 'Thẻ thanh toán', 'Card Payment', '{}', 3),
    ('PAYMENT_METHOD', 'OTHER', 'Phương thức khác', 'Other', '{}', 4);

-- 6. WORKFLOW_STATUS
INSERT OR IGNORE INTO system_master_items (category, code, name_vi, name_en, metadata_json, sort_order) VALUES
    ('WORKFLOW_STATUS', 'DRAFT', 'Nháp', 'Draft', '{}', 1),
    ('WORKFLOW_STATUS', 'SUBMITTED', 'Đã trình duyệt', 'Submitted', '{}', 2),
    ('WORKFLOW_STATUS', 'UNDER_REVIEW', 'Đang kiểm tra', 'Under Review', '{}', 3),
    ('WORKFLOW_STATUS', 'APPROVED', 'Đã phê duyệt', 'Approved', '{}', 4),
    ('WORKFLOW_STATUS', 'REJECTED', 'Từ chối', 'Rejected', '{}', 5),
    ('WORKFLOW_STATUS', 'POSTED', 'Đã ghi sổ', 'Posted', '{}', 6),
    ('WORKFLOW_STATUS', 'VOIDED', 'Đã hủy ghi sổ', 'Voided', '{}', 7),
    ('WORKFLOW_STATUS', 'CANCELLED', 'Đã hủy', 'Cancelled', '{}', 8),
    ('WORKFLOW_STATUS', 'ARCHIVED', 'Đã lưu trữ', 'Archived', '{}', 9);

-- 7. DOCUMENT_CATEGORY
INSERT OR IGNORE INTO system_master_items (category, code, name_vi, name_en, metadata_json, sort_order) VALUES
    ('DOCUMENT_CATEGORY', 'INVOICE', 'Hóa đơn', 'Invoice', '{}', 1),
    ('DOCUMENT_CATEGORY', 'CONTRACT', 'Hợp đồng', 'Contract', '{}', 2),
    ('DOCUMENT_CATEGORY', 'BANK_STATEMENT', 'Sao kê ngân hàng', 'Bank Statement', '{}', 3),
    ('DOCUMENT_CATEGORY', 'DELIVERY_NOTE', 'Phiếu giao hàng', 'Delivery Note', '{}', 4),
    ('DOCUMENT_CATEGORY', 'RECEIPT', 'Biên lai / Chứng từ thu', 'Receipt', '{}', 5),
    ('DOCUMENT_CATEGORY', 'OTHER', 'Tài liệu khác', 'Other Document', '{}', 6);
