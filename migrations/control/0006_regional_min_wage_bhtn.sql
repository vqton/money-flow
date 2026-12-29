-- Control Plane: Regional Minimum Wage (Vùng I-IV) & Unemployment Insurance (BHTN) Cap Multiplier

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'UNEMPLOYMENT_CAP_MULTIPLIER', 20.0000, '2016-01-01', NULL, 'Luật Việc làm', 'Hệ số trần đóng BHTN (20 lần lương tối thiểu vùng)'
WHERE NOT EXISTS (
    SELECT 1 FROM statutory_policy_params WHERE param_key = 'UNEMPLOYMENT_CAP_MULTIPLIER' AND effective_from = '2016-01-01'
);

-- NĐ 74/2024/NĐ-CP (01/07/2024 - 31/12/2025)
INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'REGIONAL_MIN_WAGE_1', 4960000.0000, '2024-07-01', '2025-12-31', 'NĐ 74/2024/NĐ-CP', 'Lương tối thiểu vùng I (07/2024 - 12/2025)'
WHERE NOT EXISTS (SELECT 1 FROM statutory_policy_params WHERE param_key = 'REGIONAL_MIN_WAGE_1' AND effective_from = '2024-07-01');

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'REGIONAL_MIN_WAGE_2', 4410000.0000, '2024-07-01', '2025-12-31', 'NĐ 74/2024/NĐ-CP', 'Lương tối thiểu vùng II (07/2024 - 12/2025)'
WHERE NOT EXISTS (SELECT 1 FROM statutory_policy_params WHERE param_key = 'REGIONAL_MIN_WAGE_2' AND effective_from = '2024-07-01');

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'REGIONAL_MIN_WAGE_3', 3860000.0000, '2024-07-01', '2025-12-31', 'NĐ 74/2024/NĐ-CP', 'Lương tối thiểu vùng III (07/2024 - 12/2025)'
WHERE NOT EXISTS (SELECT 1 FROM statutory_policy_params WHERE param_key = 'REGIONAL_MIN_WAGE_3' AND effective_from = '2024-07-01');

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'REGIONAL_MIN_WAGE_4', 3450000.0000, '2024-07-01', '2025-12-31', 'NĐ 74/2024/NĐ-CP', 'Lương tối thiểu vùng IV (07/2024 - 12/2025)'
WHERE NOT EXISTS (SELECT 1 FROM statutory_policy_params WHERE param_key = 'REGIONAL_MIN_WAGE_4' AND effective_from = '2024-07-01');

-- NĐ 293/2025/NĐ-CP (01/01/2026 - 31/12/2026)
INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'REGIONAL_MIN_WAGE_1', 5310000.0000, '2026-01-01', '2026-12-31', 'NĐ 293/2025/NĐ-CP', 'Lương tối thiểu vùng I (2026)'
WHERE NOT EXISTS (SELECT 1 FROM statutory_policy_params WHERE param_key = 'REGIONAL_MIN_WAGE_1' AND effective_from = '2026-01-01');

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'REGIONAL_MIN_WAGE_2', 4730000.0000, '2026-01-01', '2026-12-31', 'NĐ 293/2025/NĐ-CP', 'Lương tối thiểu vùng II (2026)'
WHERE NOT EXISTS (SELECT 1 FROM statutory_policy_params WHERE param_key = 'REGIONAL_MIN_WAGE_2' AND effective_from = '2026-01-01');

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'REGIONAL_MIN_WAGE_3', 4140000.0000, '2026-01-01', '2026-12-31', 'NĐ 293/2025/NĐ-CP', 'Lương tối thiểu vùng III (2026)'
WHERE NOT EXISTS (SELECT 1 FROM statutory_policy_params WHERE param_key = 'REGIONAL_MIN_WAGE_3' AND effective_from = '2026-01-01');

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'REGIONAL_MIN_WAGE_4', 3700000.0000, '2026-01-01', '2026-12-31', 'NĐ 293/2025/NĐ-CP', 'Lương tối thiểu vùng IV (2026)'
WHERE NOT EXISTS (SELECT 1 FROM statutory_policy_params WHERE param_key = 'REGIONAL_MIN_WAGE_4' AND effective_from = '2026-01-01');

-- NĐ 399/2026/NĐ-CP (từ 01/01/2027)
INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'REGIONAL_MIN_WAGE_1', 5700000.0000, '2027-01-01', NULL, 'NĐ 399/2026/NĐ-CP', 'Lương tối thiểu vùng I (từ 2027)'
WHERE NOT EXISTS (SELECT 1 FROM statutory_policy_params WHERE param_key = 'REGIONAL_MIN_WAGE_1' AND effective_from = '2027-01-01');

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'REGIONAL_MIN_WAGE_2', 5080000.0000, '2027-01-01', NULL, 'NĐ 399/2026/NĐ-CP', 'Lương tối thiểu vùng II (từ 2027)'
WHERE NOT EXISTS (SELECT 1 FROM statutory_policy_params WHERE param_key = 'REGIONAL_MIN_WAGE_2' AND effective_from = '2027-01-01');

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'REGIONAL_MIN_WAGE_3', 4450000.0000, '2027-01-01', NULL, 'NĐ 399/2026/NĐ-CP', 'Lương tối thiểu vùng III (từ 2027)'
WHERE NOT EXISTS (SELECT 1 FROM statutory_policy_params WHERE param_key = 'REGIONAL_MIN_WAGE_3' AND effective_from = '2027-01-01');

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'REGIONAL_MIN_WAGE_4', 4040000.0000, '2027-01-01', NULL, 'NĐ 399/2026/NĐ-CP', 'Lương tối thiểu vùng IV (từ 2027)'
WHERE NOT EXISTS (SELECT 1 FROM statutory_policy_params WHERE param_key = 'REGIONAL_MIN_WAGE_4' AND effective_from = '2027-01-01');
