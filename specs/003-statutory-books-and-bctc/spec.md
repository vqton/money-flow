# Feature Specification: Chặn 1 — Statutory Books & Full TT99/2025 Financial Statements (`B 01-DN`, `B 02-DN`, `B 03-DN`, `B 09-DN`)

**Feature Branch**: `main`

**Created**: 2026-12-23

**Status**: Draft

**Input**: User description: "Chặn 1 — Opening Balances (`opening-balances`), General Ledger & General Journal (`general-ledger` / NKC), Statutory `B 01-DN` with full TT99/2025 line codes, non-netting `131`/`331` partner advances, and opening-year comparison, `B 02-DN` prior-period comparison, `B 03-DN` Cash Flow Statement (Direct Method), and `B 09-DN` Financial Statement Notes."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Opening Balances & General Ledger / General Journal (Luật 88/2015 Đ.24–26) (Priority: P1)

An accountant onboarding an existing company posts opening balances (`POST /api/v1/accounting/opening-balances`) on the opening date of the first fiscal period (`SUM(debit) == SUM(credit) > 0`), and can query `GET /api/v1/accounting/opening-balances` and `GET /api/v1/accounting/general-ledger` (Sổ cái theo tài khoản kèm Số dư đầu kỳ, Phát sinh Nợ/Có, Số dư cuối kỳ, và Nhật ký chung) for any date/period range.

**Why this priority**: Without `opening-balances` and `general-ledger`, opening balances cannot be persisted via API and statutory accounting books (`Sổ cái` & `Nhật ký chung`) cannot be produced.

**Independent Test**: Post balanced opening balances (`1111` Dr `500,000,000`, `4111` Cr `500,000,000`) -> `201`, post a voucher in `2026-01`, query `GET /api/v1/accounting/general-ledger?account_code=1111&from_date=2026-01-01&to_date=2026-01-31` and verify opening balance, movements, and ending balance reconcile.

**Acceptance Scenarios**:

1. **Given** an active client with an open period, **When** posting balanced opening balances (`SUM(debit) == SUM(credit) > 0`) with valid active COA accounts, **Then** the system posts an `OPENING` voucher atomically with `audit_logs` (`OPENING_BALANCES`) and idempotent replay (`201 -> 200`).
2. **Given** unbalanced opening balances (`SUM(debit) != SUM(credit)`) or a closed period, **When** calling `POST /api/v1/accounting/opening-balances`, **Then** the system rejects with `422 Unprocessable Entity`.
3. **Given** posted vouchers and opening balances, **When** calling `GET /api/v1/accounting/general-ledger`, **Then** the system returns chronological `POSTED`/`REVERSED` journal lines (`Nhật ký chung`) and, when `account_code` is provided, exact `opening_debit`, `opening_credit`, `period_debit`, `period_credit`, `closing_debit`, `closing_credit` (`Sổ cái`).

---

### User Story 2 - Statutory `B 01-DN` (TT99/2025 Line Codes, Non-Netting `131`/`331`, Opening Comparison) & `B 02-DN` Prior-Period Comparison (Priority: P2)

An accountant generates `B 01-DN` (`GET /api/v1/reports/balance-sheet?as_of=YYYY-MM-DD`) and receives full statutory Circular 99/2025/TT-BTC line items (`100`..`440`) with both **Số cuối kỳ** (`closing_amount`) and **Số đầu năm** (`opening_amount`), strictly separating customer credit advances (`131` credit by partner -> `312`) and supplier debit advances (`331` debit by partner -> `132`) without netting. `B 02-DN` (`GET /api/v1/reports/income-statement?period_code=YYYY-MM`) includes `prior_period` comparison figures alongside current period.

**Why this priority**: Current `balance_sheet` only returns 3 aggregate totals and nets `131`/`331` advances, which fails TT99/2025 & VAS 21 statutory presentation.

**Independent Test**: Post a customer advance (`Cr 131` `100,000` for Customer A) and a customer receivable (`Dr 131` `250,000` for Customer B), call `GET /api/v1/reports/balance-sheet`, and verify line `131` (`Phải thu ngắn hạn của khách hàng`) = `250,000` and line `312` (`Người mua trả tiền trước ngắn hạn`) = `100,000` (non-netted!), and `total_assets == total_liabilities + total_equity` (`is_balanced == true`).

**Acceptance Scenarios**:

1. **Given** Customer A has net credit balance `100,000` on `131` and Customer B has net debit balance `250,000` on `131`, **When** generating `B 01-DN`, **Then** `131` = `250,000` (Asset) and `312` = `100,000` (Liability), and `total_assets == total_liabilities + total_equity`.
2. **Given** Supplier X has net debit balance `80,000` on `331` and Supplier Y has net credit balance `300,000` on `331`, **When** generating `B 01-DN`, **Then** `132` = `80,000` (Asset) and `311` = `300,000` (Liability).
3. **Given** prior fiscal period data, **When** calling `GET /api/v1/reports/income-statement?period_code=2026-02`, **Then** response preserves all existing current-period fields and adds `prior_period` with `2026-01` (or `prior_year` when `compare_to` is specified) values.

---

### User Story 3 - `B 03-DN` Cash Flow Statement (Direct Method — VAS 24 / TT99/2025) (Priority: P3)

An accountant generates `B 03-DN` (`GET /api/v1/reports/cash-flow?from_date=YYYY-MM-DD&to_date=YYYY-MM-DD`) using the Direct Method derived from counterpart lines of `111*`/`112*` vouchers, classified into Operating (`HĐKD`, lines `01`–`20`), Investing (`HĐĐT`, lines `21`–`30`), and Financing (`HĐTC`, lines `31`–`40`), with exact cash reconciliation (`net_cash_flow (50) + opening_cash (60) == closing_cash (70) == 111*+112* on B 01-DN`).

**Why this priority**: Completes the missing mandatory Cash Flow Statement (`B 03-DN`) in the core statutory financial statement set.

**Independent Test**: Post capital contribution (`Dr 1111 / Cr 4111` `500,000`), cash sale (`Dr 1111 / Cr 5111+3331` `110,000`), and cash supplier payment (`Dr 331 / Cr 1111` `60,000`), call `GET /api/v1/reports/cash-flow`, and verify Operating = `+50,000`, Financing = `+500,000`, `closing_cash (70)` = `550,000` matching `B 01-DN` line `110`.

---

### User Story 4 - `B 09-DN` Financial Statement Notes (Thuyết minh BCTC — TT99/2025) (Priority: P4)

An accountant retrieves structured `B 09-DN` data (`GET /api/v1/reports/financial-notes?as_of=YYYY-MM-DD&period_code=YYYY-MM`) summarizing company accounting regime/policies (`company_profile`), cash & bank breakdown (`111`/`112`), receivables/payables (`131`/`331` + advances), inventory (`156` by item/warehouse), fixed assets (`211`/`214`), taxes (`133`/`333`), equity (`411`/`421`), and revenue/COGS/expense breakdown (`511`/`521`/`632`/`641`/`642`).

**Why this priority**: Completes the 4th mandatory component of a statutory Vietnamese Financial Statements package (`B 01-DN`, `B 02-DN`, `B 03-DN`, `B 09-DN`).

**Independent Test**: Call `GET /api/v1/reports/financial-notes?as_of=2026-12-31&period_code=2026-12` and verify cash, AR/AP, inventory, tax, equity, and P&L sections reconcile with `B 01-DN` and `B 02-DN`.

---

### Edge Cases

- What happens when `B 01-DN` includes contra-asset `214*` (`Hao mòn TSCĐ`, normal `CREDIT`)? `214*` must reduce `220` (`Tài sản cố định`: `211* - |214*|`), not inflate liabilities.
- What happens when `131` or `331` has manual JV lines without `ar_ap_ledger` partner rows? Unallocated JV residual on `131` stays in `131` (or `312` if net credit) while `ar_ap_ledger` partner balances are classified per partner (`debit > 0` -> `131`, `credit > 0` -> `312`) so `131 - 312` ALWAYS equals GL `131*` net balance and `total_assets == total_liabilities + total_equity` holds 100%!
- What happens when a single voucher debits/credits `111*`/`112*` against multiple counterpart accounts (e.g. `Dr 1111 110 / Cr 5111 100 / Cr 3331 10`) in `B 03-DN`? Each `111*`/`112*` cash flow must be allocated proportionally across non-cash counterpart lines (or classified cleanly, excluding internal `111 <-> 112` transfers so internal cash moves net to `0`) so `SUM(lines 01..40) == actual change in 111*+112*`!

## Requirements *(mandatory)*

- **FR-001**: `POST /api/v1/accounting/opening-balances` MUST validate `SUM(debit) == SUM(credit) > 0`, active COA accounts, open period, idempotency, and post atomically with `audit_logs`. `GET /api/v1/accounting/opening-balances` MUST return current opening-balance lines.
- **FR-002**: `GET /api/v1/accounting/general-ledger` MUST support `account_code` (optional), `from_date`, `to_date`, returning `opening_balance`, `entries` (`POSTED`/`REVERSED` only), `period_debit`, `period_credit`, and `closing_balance`.
- **FR-003**: `GET /api/v1/reports/balance-sheet` MUST preserve `as_of`, `total_assets`, `total_liabilities`, `total_equity`, `is_balanced` AND add `lines: Vec<BalanceSheetLineDto>` (`code`, `name_vi`, `opening_amount`, `closing_amount`) implementing non-netting `131`/`331` partner classification and `214*` contra-asset handling.
- **FR-004**: `GET /api/v1/reports/income-statement` MUST preserve all existing fields and add `prior_period: Option<IncomeStatementSummaryDto>`.
- **FR-005**: `GET /api/v1/reports/cash-flow` (`B 03-DN`) MUST implement Direct Method cash flow classification (`HĐKD`, `HĐĐT`, `HĐTC`), exclude internal `111* <-> 112*` transfers from net flow, and satisfy `opening_cash + net_cash_flow == closing_cash == (111* + 112*)`.
- **FR-006**: `GET /api/v1/reports/financial-notes` (`B 09-DN`) MUST return structured JSON notes reconciling with `B 01-DN` and `B 02-DN`.
- **FR-007**: All new/updated endpoints MUST be documented in `docs/api/openapi.yaml` and covered by unit + live PostgreSQL integration tests.

## Success Criteria *(mandatory)*

- **SC-001**: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and all PostgreSQL integration tests pass 100%.
- **SC-002**: `B 01-DN` `is_balanced == true` even with mixed `131` credit advances and `331` debit advances; `B 03-DN` `closing_cash == B 01-DN line 110` (`111* + 112*`).
