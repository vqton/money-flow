-- Control Plane: Update INSURANCE_BASE_REF_SALARY per NĐ 161/2026/NĐ-CP (2,530,000 VND from 2026-07-01)

UPDATE statutory_policy_params
SET effective_to = '2026-06-30'
WHERE param_key = 'INSURANCE_BASE_REF_SALARY'
  AND effective_from = '2024-07-01'
  AND effective_to IS NULL
  AND NOT EXISTS (
      SELECT 1 FROM statutory_policy_params
      WHERE param_key = 'INSURANCE_BASE_REF_SALARY'
        AND effective_from >= '2026-07-01'
  );

INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
SELECT 'INSURANCE_BASE_REF_SALARY', 2530000.0000, '2026-07-01', NULL, 'NĐ 161/2026/NĐ-CP', 'Mức lương cơ sở / tham chiếu đóng BHXH (từ 01/07/2026)'
WHERE NOT EXISTS (
    SELECT 1 FROM statutory_policy_params
    WHERE param_key = 'INSURANCE_BASE_REF_SALARY'
      AND (effective_to IS NULL OR effective_to >= '2026-07-01')
);
