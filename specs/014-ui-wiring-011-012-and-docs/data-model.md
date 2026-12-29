# Data Model (Frontend DTOs & UI State): `014-ui-wiring-011-012-and-docs`

All monetary fields use decimal `string` values (`NUMERIC(18,4)` / `rust_decimal::Decimal`), validated via `BigInt` scaled arithmetic in the browser.

## 1. Fixed Asset Disposal (`assetsApi`)
- **DisposeAssetPayload**
  - `disposal_date: string` (`YYYY-MM-DD`, checked against `accounting_periods` open range)
  - `reason: string` (required, non-empty)
  - `proceeds_amount?: string` (decimal `>= 0`, default `'0'`)
  - `vat_rate?: string` (`'0' | '5' | '8' | '10' | 'KCT'`)
  - `settlement_method?: 'CASH' | 'BANK' | 'RECEIVABLE'` (required when `proceeds_amount > 0`)
  - `cash_account_code?: string`
  - `bank_account_id?: number`
  - `customer_id?: number`
  - `idempotency_key: string`
- **FixedAssetDisposalDto**
  - `id: number`
  - `asset_id: number`
  - `disposal_date: string`
  - `period_code: string`
  - `reason: string`
  - `original_cost: string`
  - `accumulated_depreciation: string`
  - `net_book_value: string`
  - `proceeds_amount: string`
  - `vat_rate: string`
  - `vat_amount: string`
  - `voucher_id: number`
  - `created_at: string`

## 2. Multi-Currency AR/AP Settlement (`treasuryApi`)
- **CustomerReceiptPayload / SupplierPaymentPayload (extensions)**
  - `currency_code?: string` (default `'VND'`)
  - `exchange_rate?: string` (positive decimal string, required when `currency_code !== 'VND'`)
- **OpenInvoiceDto (extension)**
  - `currency_code?: string` (default `'VND'`)
- **TreasurySettlementResult (extension)**
  - `currency_code?: string`
  - `exchange_rate?: string`
  - `realized_fx_gain_loss?: string`

## 3. Regime-Aware Reports & Annual Tax Finalization (`reportingApi`, `taxApi`)
- **BalanceSheetDto / IncomeStatementDto**
  - `regime_code?: 'TT99_2025' | 'TT133_2016'`
  - `form_code?: string` (`'B 01-DN'`, `'B01a-DNN'`, `'B 02-DN'`, `'B02-DNN'`)
- **Annual Tax Finalization Params**
  - `tax_year: number` (4-digit year, e.g. `2026`, derived from active period year by default)

## 4. Client Backup Bundle (`opsApi`)
- **BackupManifestDto**
  - `version: string`
  - `company_id: string`
  - `regime_code: string`
  - `created_at: string`
  - `created_by: string`
  - `row_counts: Record<string, number>`
  - `sha256_checksum: string`
- **ClientBackupBundleDto**
  - `manifest: BackupManifestDto`
  - `tables: Record<string, unknown[]>`
- **BackupVerifyResultDto**
  - `valid: boolean`
  - `company_id: string`
  - `regime_code: string`
  - `sha256_checksum: string`
  - `reason?: string`
- **BackupRestoreResultDto**
  - `restored: boolean`
  - `company_id: string`
  - `total_rows: number`
