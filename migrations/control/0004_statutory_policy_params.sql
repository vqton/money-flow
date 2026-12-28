-- Control Plane: Effective-Dated Vietnamese Statutory Policy Parameters

CREATE TABLE IF NOT EXISTS statutory_policy_params (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    param_key VARCHAR(64) NOT NULL,
    param_value NUMERIC(18,4) NOT NULL CHECK (param_value >= 0),
    effective_from DATE NOT NULL,
    effective_to DATE NULL,
    legal_basis VARCHAR(128) NOT NULL,
    description VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (effective_to IS NULL OR effective_to >= effective_from)
);

CREATE INDEX IF NOT EXISTS idx_statutory_policy_params_key_dates
    ON statutory_policy_params (param_key, effective_from, effective_to);

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'PIT_PERSONAL_DEDUCTION', 11000000.0000, '2020-07-01', '2025-12-31', 'NQ 954/2020/UBTVQH14', 'Giảm trừ gia cảnh bản thân (2020-2025)'
WHERE NOT EXISTS (
    SELECT 1 FROM statutory_policy_params WHERE param_key = 'PIT_PERSONAL_DEDUCTION' AND effective_from = '2020-07-01'
);

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'PIT_PERSONAL_DEDUCTION', 15500000.0000, '2026-01-01', NULL, 'Luật Thuế TNCN 2026', 'Giảm trừ gia cảnh bản thân (từ 2026)'
WHERE NOT EXISTS (
    SELECT 1 FROM statutory_policy_params WHERE param_key = 'PIT_PERSONAL_DEDUCTION' AND effective_from = '2026-01-01'
);

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'PIT_DEPENDENT_DEDUCTION', 4400000.0000, '2020-07-01', '2025-12-31', 'NQ 954/2020/UBTVQH14', 'Giảm trừ người phụ thuộc (2020-2025)'
WHERE NOT EXISTS (
    SELECT 1 FROM statutory_policy_params WHERE param_key = 'PIT_DEPENDENT_DEDUCTION' AND effective_from = '2020-07-01'
);

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'PIT_DEPENDENT_DEDUCTION', 6200000.0000, '2026-01-01', NULL, 'Luật Thuế TNCN 2026', 'Giảm trừ người phụ thuộc (từ 2026)'
WHERE NOT EXISTS (
    SELECT 1 FROM statutory_policy_params WHERE param_key = 'PIT_DEPENDENT_DEDUCTION' AND effective_from = '2026-01-01'
);

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'VAT_REDUCED_RATE', 0.0800, '2025-07-01', '2026-12-31', 'NQ 204/2025/QH15 & NĐ 174/2025/NĐ-CP', 'Thuế suất GTGT giảm 8% (đến hết 31/12/2026)'
WHERE NOT EXISTS (
    SELECT 1 FROM statutory_policy_params WHERE param_key = 'VAT_REDUCED_RATE' AND effective_from = '2025-07-01'
);

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'CIT_STANDARD_RATE', 0.2000, '2016-01-01', NULL, 'Luật Thuế TNDN', 'Thuế suất thuế TNDN phổ thông (20%)'
WHERE NOT EXISTS (
    SELECT 1 FROM statutory_policy_params WHERE param_key = 'CIT_STANDARD_RATE' AND effective_from = '2016-01-01'
);

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'INSURANCE_BASE_REF_SALARY', 2340000.0000, '2024-07-01', NULL, 'NĐ 73/2024/NĐ-CP', 'Mức lương cơ sở / tham chiếu đóng BHXH'
WHERE NOT EXISTS (
    SELECT 1 FROM statutory_policy_params WHERE param_key = 'INSURANCE_BASE_REF_SALARY' AND effective_from = '2024-07-01'
);

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'INSURANCE_CAP_MULTIPLIER', 20.0000, '2016-01-01', NULL, 'Luật BHXH', 'Hệ số trần đóng BHXH/BHYT (20 lần mức tham chiếu)'
WHERE NOT EXISTS (
    SELECT 1 FROM statutory_policy_params WHERE param_key = 'INSURANCE_CAP_MULTIPLIER' AND effective_from = '2016-01-01'
);
