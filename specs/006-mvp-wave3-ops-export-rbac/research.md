# Research: MVP Wave 3 — Statutory Printouts/Excel, Document Storage & RBAC

## Decisions

1. **Excel (`.xlsx`) Generation (`rust_xlsxwriter = "0.79"`):**
   - **Decision:** Generate `.xlsx` workbooks on the Rust backend using `rust_xlsxwriter` instead of frontend SheetJS.
   - **Rationale:** Pure Rust, zero C dependencies, keeps `Decimal` precision intact (formats numbers via `f64` only at Excel cell write or string/currency format, with exact server-side totals), and avoids adding heavy `xlsx` JS bundle bloat.
   - **Supported books:** `nkc` (`S03a-DN`), `general-ledger` (`S03b-DN`), `trial-balance`, `ar-ap` (`131/331`), `inventory-card` (`S12-DN`), `b01-dn`, `b02-dn`, `b03-dn`.

2. **Statutory Voucher Printouts:**
   - **Decision:** Frontend React print component (`PrintableVoucherModal` + `amountInWordsVi(decimalStr)` using `BigInt`) with `@media print` A4/A5 CSS.
   - **Rationale:** Instant preview before printing, zero PDF-engine binary dependencies (`wkhtmltopdf`/`chromium`) on on-prem Windows/Linux servers, exact `BigInt` Vietnamese words (`Một triệu đồng chẵn`).

3. **Document Binary Upload & Storage (`src/ops/mod.rs`):**
   - **Decision:** Add `sha2 = "0.10"` and `base64 = "0.22"` to `Cargo.toml`; accept JSON `{ doc_type, file_name, content_type, content_base64, linked_voucher_id }` (decoded max 10 MiB; `JsonConfig` limit 16 MiB). Store files under `{DOCUMENT_STORAGE_DIR}/{company_id}/{uuid}` (server-generated key, never user path).
   - **Rationale:** Reuses `apiFetch` + `X-Client-Context` without adding `actix-multipart` temp-file handling; server computes SHA-256 and enforces `company_id` ownership on download.

4. **RBAC & Firm Settings (`migrations/control/0003_rbac_and_firm_settings.sql`):**
   - **Decision:** Add `role VARCHAR(32) NOT NULL DEFAULT 'ADMIN'` to `provider_users` (`ADMIN`, `CHIEF_ACCOUNTANT`, `ACCOUNTANT`) and `firm_settings` singleton table (`id = 1`).
   - **Rationale:** Existing seeded admin retains `ADMIN` automatically; `GET /api/v1/auth/me` exposes `role` and `is_system_admin` (`role == "ADMIN"`), satisfying Constitution Principle II (server-derived roles).
