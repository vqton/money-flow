# Accounting Regime Matrix (Layer 2)

| Regime Code | Name (VI) | Legal Basis | Effective From | Target Entities |
|---|---|---|---|---|
| `TT99_2025` | Chế độ kế toán doanh nghiệp (TT 99/2025/TT-BTC) | `TT-99-2025` | 2026-01-01 | Doanh nghiệp nói chung |
| `TT133_2016` | Chế độ kế toán DNNVV (TT 133/2016/TT-BTC) | `TT-133-2016` | 2017-01-01 | Doanh nghiệp nhỏ và vừa |

## Ownership & Upgrade Rules
1. Layer 2 templates live in `registry.db` and are versioned (`dataset_id`, `version`, `effective_from`, `checksum`).
2. Provisioning into `{company_id}.db` uses `INSERT OR IGNORE` so client-owned accounts and historical transactions are **never** overwritten.
3. Changing a client's active regime requires explicit `ChiefAccountant` / `SystemAdmin` action and is recorded in `client_regulatory_profiles`.
