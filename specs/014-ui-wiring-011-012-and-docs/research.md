# Research & Design Decisions: `014-ui-wiring-011-012-and-docs`

## 1. Fixed Asset Disposal UI Placement & Decimal Validation
- **Decision:** Add a "Thanh lý / Nhượng bán" action button per `ACTIVE` asset row and a "Lịch sử thanh lý" tab/table inside `frontend/src/pages/assets/AssetsPrepaidPage.tsx`, backed by `assetsApi.disposeAsset(id, payload)` and `assetsApi.listDisposals()`.
- **Rationale:** Keeps fixed-asset lifecycle (register, depreciate, dispose, disposal audit history) in one cohesive module (`ACC-AST-001`) without adding extra top-level navigation routes. Monetary `proceeds_amount` uses string-backed `BigInt` decimal validation (`DECIMAL_RE` / `parseDecimalScaled`) and disables submit when the selected `disposal_date` falls inside a `CLOSED` accounting period.
- **Alternatives considered:** Separate top-level route for disposals — rejected to avoid fragmenting asset management.

## 2. Multi-Currency AR/AP Settlement UI (`CashBankFormPage.tsx`)
- **Decision:** Extend `CustomerReceiptPayload`, `SupplierPaymentPayload`, `OpenInvoiceDto`, and `TreasurySettlementResult` in `frontend/src/api/client.ts` with optional `currency_code`, `exchange_rate`, and realized FX fields, and add currency selector + positive decimal `exchange_rate` input + currency-filtered open-invoice matching in `frontend/src/pages/cash/CashBankFormPage.tsx`.
- **Rationale:** Reuses existing AR/AP receipt and payment flow (`CashBankFormPage.tsx`) while enforcing `currency_code !== 'VND' => exchange_rate > 0` via scaled `BigInt` decimal validation (`parseDecimalScaled`), preserving `idempotency_key` until `onSuccess`, and showing `useQuery` error `Alert`s instead of silent fallbacks.
- **Alternatives considered:** Separate FX settlement page — rejected because Vietnamese accountants record foreign-currency customer receipts and supplier payments in the same Cash/Bank voucher entry workflow.

## 3. Regime-Aware Financial Statements & Annual Tax Finalization XML
- **Decision:**
  - In `frontend/src/pages/reporting/FinancialStatementsPage.tsx`, consume `regime_code` and `form_code` from `BalanceSheetDto` / `IncomeStatementDto` / `setupApi.getConfig` so `TT133_2016` renders `B01a-DNN` / `B02-DNN` labels and `TT99_2025` renders `B 01-DN` / `B 02-DN` labels, while preserving `downloadHtkkBctcXml`.
  - In `frontend/src/pages/reporting/VatDeclarationPage.tsx` (which already hosts VAT + CIT Provision `8211`/`3334`), add a tax-year selector and download buttons for `taxApi.downloadHtkkCit03TndnXml(taxYear)` (`03/TNDN`) and `taxApi.downloadHtkkPit05QttXml(taxYear)` (`05/QTT-TNCN`).
- **Rationale:** `VatDeclarationPage.tsx` (`ACC-TAX-001`) already groups VAT + CIT tax workflows; adding annual `03/TNDN` and `05/QTT-TNCN` HTKK XML downloads there keeps all GDT/HTKK tax filings in one workspace.
- **Alternatives considered:** Putting `03/TNDN` and `05/QTT-TNCN` in `FinancialStatementsPage.tsx` — rejected since financial statements (`B01`/`B02`/`B03`) are distinct from tax return declarations (`01/GTGT`, `03/TNDN`, `05/QTT-TNCN`).

## 4. Admin-Only Client Backup, Verify & Restore (`DbHealthPage.tsx`)
- **Decision:** Replace the static sample table in `frontend/src/pages/firm/DbHealthPage.tsx` (`FIRM-OPS-001`) with real `opsApi.exportBackup()`, `opsApi.verifyBackup(bundle)`, and `opsApi.restoreBackup(bundle)` actions, gated by `me.is_system_admin` passed from `WorkspacePage.tsx` (derived from `GET /api/v1/auth/me`, never from `username`).
- **Rationale:** `DbHealthPage.tsx` already sits at `FIRM-OPS-001` ("Sức khỏe CSDL & Sao lưu") and previously held a placeholder row; wiring real `opsApi` backup/verify/restore eliminates the static stub and fulfills Law 88/2015/QH13 archival & disaster recovery in the UI.
- **Alternatives considered:** Creating a second ops page — rejected to avoid duplicating `FIRM-OPS-001`.

## 5. README Sync & CI Verification
- **Decision:** Update `README.md` to document delivered `011`–`014` features (subledger void & reversal, asset disposal, multi-currency FX settlements, `TT133_2016` vs `TT99_2025` reports, `03/TNDN` & `05/QTT-TNCN` HTKK XML, client backup/verify/restore, and regime header sync), regenerate `frontend/src/api/schema.d.ts` if needed, run full Rust + Vitest + Vite build gates, and check GitHub Actions CI status.
- **Rationale:** Satisfies Constitution IV and `GEMINI.md` README Sync gate.
