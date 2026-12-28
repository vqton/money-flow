# Data Model: 008-statutory-policy-params

## Control Plane Migration (`migrations/control/0004_statutory_policy_params.sql`)

```sql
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
```

### Seeded Rows (Idempotent `WHERE NOT EXISTS`)
- `PIT_PERSONAL_DEDUCTION`: `11000000` (`2020-07-01`..`2025-12-31`, `NQ 954/2020/UBTVQH14`), `15500000` (`2026-01-01`..`NULL`, `2026 PIT`)
- `PIT_DEPENDENT_DEDUCTION`: `4400000` (`2020-07-01`..`2025-12-31`), `6200000` (`2026-01-01`..`NULL`)
- `VAT_REDUCED_RATE`: `0.0800` (`2025-07-01`..`2026-12-31`, `NQ 204/2025/QH15 & NĐ 174/2025/NĐ-CP`)
- `CIT_STANDARD_RATE`: `0.2000` (`2016-01-01`..`NULL`, `Luật Thuế TNDN`)
- `INSURANCE_BASE_REF_SALARY`: `2340000` (`2024-07-01`..`NULL`, `NĐ 73/2024/NĐ-CP`)
- `INSURANCE_CAP_MULTIPLIER`: `20` (`2016-01-01`..`NULL`, `Luật BHXH`)
