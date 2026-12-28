# Feature Specification: Chặn 2 (2A..2C) — Statutory Master Data, E-Invoices, Fixed Assets, Payroll, CIT & FX Revaluation

**Feature Branch**: `main`

**Created**: 2026-12-23

**Status**: Draft

**Input**: User description: "Chặn 2A..2C — Regime-specific COA (`TT99_2025` vs `TT133_2016`), Master Data (`uoms`, `employees`, `departments`, `currencies`), E-Invoice metadata & VAT ledger, Direct Cash/Bank vouchers, Fixed Assets (`211`/`214`) & Prepaid (`242`) depreciation/amortization, Payroll & Social Insurance (`334`/`338`/`3335`), CIT Provision (`8211`/`3334`), and Period-End FX Revaluation (`413`)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Chặn 2A: Regime Integrity, Master Data, E-Invoice VAT Ledger & Direct Cash/Bank (Priority: P1)

An accountant onboarding a company under `TT99_2025` or `TT133_2016` gets the exact statutory COA for that regime, manages `uoms`, `employees`, and `departments` master data, attaches e-invoice metadata (`invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code`) to vouchers for the statutory VAT Purchase/Sales Register (`Bảng kê 01/GTGT`), and posts direct cash/bank receipts & payments (tax payments, cash expenses, employee advances `141`, internal `111<->112` transfers).

**Independent Test**: Seed `TT133_2016` client (no `621..627`/`641`/`521`), create `uom`, `employee`, `department`, post a direct cash expense (`Dr 642 / Cr 1111`) with e-invoice metadata, and verify `GET /api/v1/tax/vat-ledger` returns the invoice row.

---

### User Story 2 - Chặn 2B: Fixed Assets (`211`/`214`) & Prepaid Expenses (`242`) Monthly Depreciation / Amortization (Priority: P2)

An accountant registers Fixed Assets (`211`/`213`) and Prepaid Expenses (`242`) with cost, start date, useful life (months), and expense account (`627`/`641`/`642`), then executes monthly depreciation/amortization (`POST /api/v1/assets/depreciate-period`, `POST /api/v1/assets/amortize-period`) which posts balanced GL vouchers (`Dr 641/642/627 / Cr 214` and `Cr 242`) idempotently for open periods only.

**Independent Test**: Register an asset (`120,000,000` VND, 12 months, `642`), run depreciation for `2026-01` -> posts `Dr 642 10,000,000 / Cr 214 10,000,000`; re-run for `2026-01` -> replays `200 OK` without duplicate posting; closed period -> `422 PERIOD_CLOSED`.

---

### User Story 3 - Chặn 2C: Payroll & Insurance (`334`/`338`/`3335`), CIT Provision (`8211`/`3334`) & FX Revaluation (`413`) (Priority: P3)

An accountant runs monthly payroll (`POST /api/v1/payroll/runs`) posting salary, statutory BHXH/BHYT/BHTN/KPCĐ (`3382`/`3383`/`3384`/`3386`), and PIT (`3335`) to GL (`Dr 641/642 / Cr 334, 338*, 3335`), calculates & posts CIT provision (`POST /api/v1/tax/cit-provision` -> `Dr 8211 / Cr 3334`), and runs period-end FX revaluation (`POST /api/v1/accounting/periods/{code}/fx-revaluation` -> `413` per VAS 10).

**Independent Test**: Run payroll for 1 employee -> verify GL balances (`SUM(debit) == SUM(credit)`); run CIT provision (`20%`) on positive taxable income -> `Dr 8211 / Cr 3334` posted and reflected in `B 02-DN` line `51` & `B 01-DN` line `313`.

## Requirements *(mandatory)*

- **FR-001 (2A)**: `default_coa_seed_for_regime(regime_code)` MUST distinguish `TT99_2025` vs `TT133_2016`.
- **FR-002 (2A)**: Add client-plane master data tables & endpoints for `uoms` (`/api/v1/accounting/uoms`), `employees` (`/api/v1/mdm/employees`), `departments` (`/api/v1/mdm/departments`), and `exchange_rates` (`/api/v1/accounting/exchange-rates`).
- **FR-003 (2A)**: Add optional e-invoice columns on `vouchers` (`invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code`) + `GET /api/v1/tax/vat-ledger` + `POST /api/v1/treasury/cash/transactions`.
- **FR-004 (2B)**: Add `fixed_assets`, `asset_depreciation_runs`, `prepaid_expenses`, `prepaid_amortization_runs` tables + CRUD & idempotent monthly run endpoints posting via `post_voucher_in_tx` inside `ensure_open_period`.
- **FR-005 (2C)**: Add `payroll_runs`, `payroll_lines` tables + `POST /api/v1/payroll/runs`; add `POST /api/v1/tax/cit-provision`; add `POST /api/v1/accounting/periods/{code}/fx-revaluation`.
- **FR-006**: All monetary/quantity/rate math MUST use `rust_decimal::Decimal` (`NUMERIC(18,4)`), parameterized SQL (`$1..$N`), `company_id` tenant isolation, and immutable `audit_logs`.

## Success Criteria *(mandatory)*

- **SC-001**: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and all PostgreSQL integration suites pass 100%.
- **SC-002**: Full end-to-end monthly close with Fixed Asset depreciation + Payroll + CIT provision produces reconciled `B 01-DN`, `B 02-DN`, `B 03-DN`, and `B 09-DN`.
