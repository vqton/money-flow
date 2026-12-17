-- Layer 2: Versioned Regulatory Reference Data (registry.db)
CREATE TABLE IF NOT EXISTS legal_instruments (
    id TEXT PRIMARY KEY NOT NULL,
    doc_number TEXT NOT NULL UNIQUE,
    title_vi TEXT NOT NULL,
    issuing_authority TEXT NOT NULL,
    effective_date TEXT NOT NULL,
    expiry_date TEXT,
    status TEXT NOT NULL DEFAULT 'ACTIVE',
    source_url TEXT NOT NULL DEFAULT '',
    verified_at TEXT NOT NULL DEFAULT '2026-01-01'
);

CREATE TABLE IF NOT EXISTS regulatory_datasets (
    id TEXT PRIMARY KEY NOT NULL,
    code TEXT NOT NULL,
    version TEXT NOT NULL,
    regime_code TEXT NOT NULL,
    title_vi TEXT NOT NULL,
    effective_from TEXT NOT NULL,
    effective_to TEXT,
    status TEXT NOT NULL DEFAULT 'Published',
    checksum TEXT NOT NULL,
    legal_instrument_id TEXT NOT NULL REFERENCES legal_instruments(id),
    UNIQUE(code, version)
);

CREATE TABLE IF NOT EXISTS regulatory_coa_templates (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    dataset_id TEXT NOT NULL REFERENCES regulatory_datasets(id),
    account_code TEXT NOT NULL,
    name_vi TEXT NOT NULL,
    level INTEGER NOT NULL DEFAULT 1,
    parent_code TEXT,
    normal_balance TEXT NOT NULL DEFAULT 'DEBIT',
    is_posting INTEGER NOT NULL DEFAULT 1,
    UNIQUE(dataset_id, account_code)
);

CREATE TABLE IF NOT EXISTS regulatory_tax_rates (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    dataset_id TEXT NOT NULL REFERENCES regulatory_datasets(id),
    tax_type TEXT NOT NULL,
    code TEXT NOT NULL,
    name_vi TEXT NOT NULL,
    rate_percent TEXT NOT NULL,
    effective_from TEXT NOT NULL,
    effective_to TEXT,
    legal_instrument_id TEXT NOT NULL REFERENCES legal_instruments(id),
    UNIQUE(dataset_id, tax_type, code)
);

-- Seed verified legal instruments
INSERT OR IGNORE INTO legal_instruments (id, doc_number, title_vi, issuing_authority, effective_date, expiry_date, status, source_url, verified_at) VALUES
('LAW-88-2015', '88/2015/QH13', 'Luật Kế toán số 88/2015/QH13', 'Quốc hội', '2017-01-01', NULL, 'ACTIVE', 'https://vbpl.vn', '2026-01-01'),
('TT-99-2025', '99/2025/TT-BTC', 'Thông tư 99/2025/TT-BTC hướng dẫn Chế độ kế toán doanh nghiệp', 'Bộ Tài chính', '2026-01-01', NULL, 'ACTIVE', 'https://mof.gov.vn', '2026-01-01'),
('TT-133-2016', '133/2016/TT-BTC', 'Thông tư 133/2016/TT-BTC hướng dẫn Chế độ kế toán doanh nghiệp nhỏ và vừa', 'Bộ Tài chính', '2017-01-01', NULL, 'ACTIVE', 'https://mof.gov.vn', '2026-01-01'),
('ND-123-2020', '123/2020/NĐ-CP', 'Nghị định 123/2020/NĐ-CP quy định về hóa đơn, chứng từ', 'Chính phủ', '2022-07-01', NULL, 'AMENDED', 'https://chinhphu.vn', '2026-01-01'),
('ND-70-2025', '70/2025/NĐ-CP', 'Nghị định 70/2025/NĐ-CP sửa đổi, bổ sung Nghị định 123/2020/NĐ-CP', 'Chính phủ', '2025-06-01', NULL, 'ACTIVE', 'https://chinhphu.vn', '2026-01-01');

-- Seed versioned regulatory datasets
INSERT OR IGNORE INTO regulatory_datasets (id, code, version, regime_code, title_vi, effective_from, effective_to, status, checksum, legal_instrument_id) VALUES
('DS-TT99-2025-V1', 'COA_TT99_2025', '1.0.0', 'TT99_2025', 'Hệ thống TK & Biểu thuế theo TT 99/2025/TT-BTC', '2026-01-01', NULL, 'Published', 'sha256-tt99-2025-v1', 'TT-99-2025'),
('DS-TT133-2016-V1', 'COA_TT133_2016', '1.0.0', 'TT133_2016', 'Hệ thống TK DNNVV theo TT 133/2016/TT-BTC', '2017-01-01', NULL, 'Published', 'sha256-tt133-2016-v1', 'TT-133-2016');

-- Seed core COA template for TT99_2025
INSERT OR IGNORE INTO regulatory_coa_templates (dataset_id, account_code, name_vi, level, parent_code, normal_balance, is_posting) VALUES
('DS-TT99-2025-V1', '1111', 'Tiền Việt Nam', 2, '111', 'DEBIT', 1),
('DS-TT99-2025-V1', '1112', 'Ngoại tệ', 2, '111', 'DEBIT', 1),
('DS-TT99-2025-V1', '1121', 'Tiền gửi ngân hàng VND', 2, '112', 'DEBIT', 1),
('DS-TT99-2025-V1', '1122', 'Tiền gửi ngân hàng ngoại tệ', 2, '112', 'DEBIT', 1),
('DS-TT99-2025-V1', '131', 'Phải thu của khách hàng', 1, NULL, 'DEBIT', 1),
('DS-TT99-2025-V1', '1331', 'Thuế GTGT được khấu trừ của hàng hóa, dịch vụ', 2, '133', 'DEBIT', 1),
('DS-TT99-2025-V1', '141', 'Tạm ứng', 1, NULL, 'DEBIT', 1),
('DS-TT99-2025-V1', '152', 'Nguyên liệu, vật liệu', 1, NULL, 'DEBIT', 1),
('DS-TT99-2025-V1', '156', 'Hàng hóa', 1, NULL, 'DEBIT', 1),
('DS-TT99-2025-V1', '211', 'Tài sản cố định hữu hình', 1, NULL, 'DEBIT', 1),
('DS-TT99-2025-V1', '214', 'Hao mòn tài sản cố định', 1, NULL, 'CREDIT', 1),
('DS-TT99-2025-V1', '242', 'Chi phí trả trước', 1, NULL, 'DEBIT', 1),
('DS-TT99-2025-V1', '331', 'Phải trả cho người bán', 1, NULL, 'CREDIT', 1),
('DS-TT99-2025-V1', '3331', 'Thuế GTGT phải nộp', 2, '333', 'CREDIT', 1),
('DS-TT99-2025-V1', '3334', 'Thuế thu nhập doanh nghiệp', 2, '333', 'CREDIT', 1),
('DS-TT99-2025-V1', '334', 'Phải trả người lao động', 1, NULL, 'CREDIT', 1),
('DS-TT99-2025-V1', '338', 'Phải trả, phải nộp khác', 1, NULL, 'CREDIT', 1),
('DS-TT99-2025-V1', '341', 'Vay và nợ thuê tài chính', 1, NULL, 'CREDIT', 1),
('DS-TT99-2025-V1', '4111', 'Vốn góp của chủ sở hữu', 2, '411', 'CREDIT', 1),
('DS-TT99-2025-V1', '4211', 'Lợi nhuận sau thuế chưa phân phối năm trước', 2, '421', 'CREDIT', 1),
('DS-TT99-2025-V1', '4212', 'Lợi nhuận sau thuế chưa phân phối năm nay', 2, '421', 'CREDIT', 1),
('DS-TT99-2025-V1', '5111', 'Doanh thu bán hàng hóa', 2, '511', 'CREDIT', 1),
('DS-TT99-2025-V1', '515', 'Doanh thu hoạt động tài chính', 1, NULL, 'CREDIT', 1),
('DS-TT99-2025-V1', '632', 'Giá vốn hàng bán', 1, NULL, 'DEBIT', 1),
('DS-TT99-2025-V1', '635', 'Chi phí tài chính', 1, NULL, 'DEBIT', 1),
('DS-TT99-2025-V1', '641', 'Chi phí bán hàng', 1, NULL, 'DEBIT', 1),
('DS-TT99-2025-V1', '642', 'Chi phí quản lý doanh nghiệp', 1, NULL, 'DEBIT', 1),
('DS-TT99-2025-V1', '711', 'Thu nhập khác', 1, NULL, 'CREDIT', 1),
('DS-TT99-2025-V1', '811', 'Chi phí khác', 1, NULL, 'DEBIT', 1),
('DS-TT99-2025-V1', '8211', 'Chi phí thuế TNDN hiện hành', 2, '821', 'DEBIT', 1),
('DS-TT99-2025-V1', '911', 'Xác định kết quả kinh doanh', 1, NULL, 'DEBIT', 1);

-- Seed core COA template for TT133_2016 (SME)
INSERT OR IGNORE INTO regulatory_coa_templates (dataset_id, account_code, name_vi, level, parent_code, normal_balance, is_posting) VALUES
('DS-TT133-2016-V1', '1111', 'Tiền Việt Nam', 2, '111', 'DEBIT', 1),
('DS-TT133-2016-V1', '1121', 'Tiền gửi ngân hàng VND', 2, '112', 'DEBIT', 1),
('DS-TT133-2016-V1', '131', 'Phải thu của khách hàng', 1, NULL, 'DEBIT', 1),
('DS-TT133-2016-V1', '1331', 'Thuế GTGT được khấu trừ của hàng hóa, dịch vụ', 2, '133', 'DEBIT', 1),
('DS-TT133-2016-V1', '156', 'Hàng hóa', 1, NULL, 'DEBIT', 1),
('DS-TT133-2016-V1', '331', 'Phải trả cho người bán', 1, NULL, 'CREDIT', 1),
('DS-TT133-2016-V1', '3331', 'Thuế GTGT phải nộp', 2, '333', 'CREDIT', 1),
('DS-TT133-2016-V1', '4111', 'Vốn góp của chủ sở hữu', 2, '411', 'CREDIT', 1),
('DS-TT133-2016-V1', '5111', 'Doanh thu bán hàng hóa', 2, '511', 'CREDIT', 1),
('DS-TT133-2016-V1', '632', 'Giá vốn hàng bán', 1, NULL, 'DEBIT', 1),
('DS-TT133-2016-V1', '6421', 'Chi phí bán hàng (TT133)', 2, '642', 'DEBIT', 1),
('DS-TT133-2016-V1', '6422', 'Chi phí quản lý doanh nghiệp (TT133)', 2, '642', 'DEBIT', 1),
('DS-TT133-2016-V1', '911', 'Xác định kết quả kinh doanh', 1, NULL, 'DEBIT', 1);

-- Seed VAT tax rate references
INSERT OR IGNORE INTO regulatory_tax_rates (dataset_id, tax_type, code, name_vi, rate_percent, effective_from, effective_to, legal_instrument_id) VALUES
('DS-TT99-2025-V1', 'VAT', 'VAT_0', 'Thuế suất GTGT 0%', '0', '2026-01-01', NULL, 'TT-99-2025'),
('DS-TT99-2025-V1', 'VAT', 'VAT_5', 'Thuế suất GTGT 5%', '5', '2026-01-01', NULL, 'TT-99-2025'),
('DS-TT99-2025-V1', 'VAT', 'VAT_8', 'Thuế suất GTGT 8% (giảm thuế)', '8', '2026-01-01', NULL, 'TT-99-2025'),
('DS-TT99-2025-V1', 'VAT', 'VAT_10', 'Thuế suất GTGT 10%', '10', '2026-01-01', NULL, 'TT-99-2025');
