# `SPEC-CASH-001`: Cash & Bank Vertical Slice

**Status:** `Approved` | **Module:** `CASH` | **Phase:** `P4` | **Spec Due:** `13/02/2027`

---

## 1. Scope, Non-Scope & Traceability

- **In Scope:**
  - **Bank Account Master Data (`bank_accounts`):** Multi-account bank registry per company (`bank_acc_no`, `bank_name`, `currency_code`, linked GL account `gl_account_code` such as `1121`/`1122`, configurable `overdraft_limit`, `is_active` lifecycle flag).
  - **Cash & Bank Vouchers (`cash_vouchers`):** Four statutory voucher kinds: Cash Receipt (`PT` — *Phiếu thu*), Cash Payment (`PC` — *Phiếu chi*), Bank Credit Advice (`BC` — *Giấy báo Có*), and Bank Debit Advice (`BN` — *Giấy báo Nợ*), using non-destructive `DRAFT → POSTED → VOIDED` lifecycle and atomic 2-line GL posting (`vouchers` + `voucher_lines`).
  - **Negative-Cash Prevention (`BR-CASH-001`):** Hard server-side balance guard at `POST` time preventing negative physical cash (`111*`, zero overdraft) and preventing bank outflows (`112*`) beyond `current_balance + overdraft_limit`.
  - **Non-Cash Payment Tax Compliance (`BR-CASH-002`):** Automatic evaluation of the `5,000,000 VND` non-cash payment threshold for `VAT` deductibility (`NĐ 181/2025/NĐ-CP Đ26`) and `CIT` deductibility (`NĐ 320/2025/NĐ-CP`), covering both single-voucher (`>= 5,000,000 VND`) and same-day/same-supplier aggregated cash payments (`>= 5,000,000 VND`), plus overdue deferred-payment VAT reduction warning (`NĐ 144/2026/NĐ-CP Đ4`).
  - **Bank Statement Import & Deterministic Auto-Matching (`BR-CASH-003`):** Importing bank statement lines and deterministically 1-to-1 matching against unmatched `POSTED` bank vouchers (`BC`/`BN`), plus protecting reconciled vouchers from `VOID` (`409 Conflict`).
- **Out of Scope (Deferred):**
  - **Loans & 30% EBITDA Interest Cap (`BR-CASH-004`, `NĐ 255/2026/NĐ-CP`):** Deferred to Phase 4b / `SPEC-TAX-001` (pending `BR-CASH-004` explicit Given/When/Then acceptance criteria).
  - **Employee Advances (`141`) & Physical Cash Count Sheets (*Kiểm kê quỹ*):** Deferred to Phase 4b operational subledger extensions (`141` is seeded in COA for direct cash voucher counterpart entries).
  - **Direct Open-Banking APIs:** Explicitly excluded by `04-module-cash.md` §1 (on-premise deployment uses file/API statement import).
- **BRD & Legal Sources (`TRACEABILITY.csv`):**
  - `BR-CASH-001`, `BR-CASH-002`, `BR-CASH-003` (`docs/brd/04-module-cash.md`).
  - Statutes in `Official_text/`: `Luật Kế toán 88/2015/QH13`, `TT 99/2025/TT-BTC`, `TT 133/2016/TT-BTC`, `NĐ 181/2025/NĐ-CP` (`Điều 26`), `NĐ 320/2025/NĐ-CP`, `NĐ 144/2026/NĐ-CP` (`Điều 4`).
  - Architecture & ADRs: `AGENTS.md` §4–5, [ADR-0003](../adr/0003-server-derived-identity.md), [ADR-0006](../adr/0006-sod-approval-threshold.md), [ADR-0007](../adr/0007-phase1-functional-currency.md), [ADR-0009](../adr/0009-hybrid-architecture.md), [SPEC-GL-001](SPEC-GL-001.md).

---

## 2. Domain Model & Invariants (Zero I/O)

- **Entities & Value Objects (`crates/domain/src/cash/` & `ids.rs`, `error.rs`):**
  - Strong UUID IDs: `BankAccountId(Uuid)`, `CashVoucherId(Uuid)`, `BankStatementLineId(Uuid)`.
  - `CashVoucherKind`: `Receipt` (`PT`), `Payment` (`PC`), `CreditAdvice` (`BC`), `DebitAdvice` (`BN`).
  - `PaymentMethod`: `Cash` (`PT`, `PC`) | `Bank` (`BC`, `BN`).
  - `CashVoucherLines`: Validated cash/bank entry `(kind, cash_account_code, counterpart_account_code, currency_code, orig_amount, fx_rate, amount_vnd)` translating deterministically into 2 balanced GL `VoucherLine`s.
  - `ComplianceAssessment`: `{ vat_deductible: bool, cit_deductible: bool, exceeds_threshold: bool, aggregated_daily_cash_vnd: Money, reason_code: Option<&'static str> }`.
  - `DeferredPaymentStatus`: `Compliant | AdjustmentRequiredVatReduction`.
  - `StatementCandidate`, `VoucherMatchCandidate`, `MatchConfidence` (`ExactWithRef | ExactAmountAndDate`), `StatementMatch`.
  - `Money = rust_decimal::Decimal` (`NON_CASH_THRESHOLD_VND = 5_000_000`).
- **Invariants (`INV-CASH-xx`):**
  - `INV-CASH-01` *(BR-CASH-001, AGENTS.md §4.1)*: All monetary amounts, balances, FX rates, and overdraft limits use `rust_decimal::Decimal` (`Money`); `VND` amounts round half-up to 0 decimal places (`BR-NFR-020`).
  - `INV-CASH-02` *(SPEC-GL-001 INV-02)*: `cash_account_code` and `counterpart_account_code` must be non-empty and distinct; `orig_amount > 0`, `fx_rate > 0`, `amount_vnd > 0`, `currency_code` is 3 uppercase ASCII letters (`fx_rate == 1` when `currency_code == "VND"`). Inflows (`PT`/`BC`) debit `cash_account_code` and credit `counterpart_account_code`; outflows (`PC`/`BN`) debit `counterpart_account_code` and credit `cash_account_code`.
  - `INV-CASH-03` *(BR-CASH-001)*: On `POST` of an outflow (`PC` or `BN`), `outflow_amount <= current_balance + overdraft_limit` where `overdraft_limit == 0` for `Cash` (`111*`) and `overdraft_limit >= 0` for `Bank` (`112*`). Violation returns `AccountingError::NegativeCashBalance(account_code)` (`422 NEGATIVE_CASH_BALANCE`).
  - `INV-CASH-04` *(BR-CASH-002, NĐ 181/2025 Đ26, NĐ 320/2025)*: Inflows (`PT`, `BC`) and bank outflows (`BN`) are exempt from non-cash expense/VAT disallowance (`vat_deductible = true`, `cit_deductible = true`). For cash outflows (`PC`), if `amount_vnd >= 5,000,000` (`CASH_SINGLE_GE_5M_VND`) OR (`has_supplier_tax_code` AND `same_day_prior_cash_total + amount_vnd >= 5,000,000`, `CASH_DAILY_AGGREGATE_GE_5M_VND`), then `vat_deductible = false`, `cit_deductible = false`, `exceeds_threshold = true`.
  - `INV-CASH-05` *(BR-CASH-002, NĐ 144/2026 Đ4)*: For deferred-payment purchases with `amount_vnd >= 5,000,000`, if `as_of_date > due_date` and `!has_non_cash_proof`, status is `AdjustmentRequiredVatReduction`.
  - `INV-CASH-06` *(BR-CASH-003)*: Bank statement auto-matching is strictly 1-to-1 and deterministic: Pass 1 matches on `(is_credit, date, amount_vnd, trimmed_non_empty_reference)` (`ExactWithRef`); Pass 2 matches remaining unmatched items on `(is_credit, date, amount_vnd)` (`ExactAmountAndDate`) **only** when the bucket contains exactly 1 unmatched statement line and 1 unmatched posted bank voucher (never guessing on ambiguous duplicates).
  - `INV-CASH-07` *(AGENTS.md §4.3, §4.5)*: Cash vouchers and bank statement lines are never physically deleted (`BEFORE DELETE` trigger on `cash_vouchers`). Voiding a reconciled cash voucher (`matched_cash_voucher_id` in `bank_statement_lines`) is blocked with `409 Conflict`. Period-lock and `Maker != Checker` SoD (`ADR-0006`) are enforced identically to `SPEC-GL-001`.

---

## 3. State Machines

| Entity | State | Trigger | Next State | Guard(s) | Allowed Role(s) | Audit Event |
|---|---|---|---|---|---|---|
| **BankAccount** | *(new)* | `create_bank_account` | `ACTIVE (1)` | Unique `(company_id, bank_acc_no)`, valid GL account, `overdraft_limit >= 0` | `ClientAccountant`, `ChiefAccountant` | `CREATE_BANK_ACCOUNT` |
| **CashVoucher** | *(new)* | `create_cash_draft` | `DRAFT` | `INV-CASH-01..02`, valid COA, active matching `bank_account` for `BC`/`BN` | `JuniorDataEntry`, `ClientAccountant`, `ChiefAccountant` | `CREATE_CASH_VOUCHER` |
| **CashVoucher** | `DRAFT` | `post_cash_voucher` | `POSTED` | Open period (`422`), SoD (`ADR-0006`), active bank account, `INV-CASH-03` balance check, `INV-CASH-04` compliance, atomic GL `POSTED` voucher + gapless `voucher_number` | `ChiefAccountant` (or `ClientAccountant` if `< threshold`) | `POST_CASH_VOUCHER` |
| **CashVoucher** | `POSTED` | `void_cash_voucher` | `VOIDED` | Open period (`422`), `Maker != Checker`, non-empty reason, not matched to statement (`409`), voids both `cash_vouchers` & linked GL `vouchers` | `ChiefAccountant` only | `VOID_CASH_VOUCHER` |
| **BankStatementLine** | `UNMATCHED` | `import_bank_statements` | `UNMATCHED` / `MATCHED` | Bank account owned by `company_id`, `amount > 0`, `INV-CASH-06` auto-match | `JuniorDataEntry`, `ClientAccountant`, `ChiefAccountant` | `IMPORT_BANK_STATEMENT`, `MATCH_BANK_STATEMENT` |

---

## 4. Data Model & Persistence (`{company_id}.db`)

Every table retains `company_id TEXT NOT NULL` as defense-in-depth (`ADR-0009`). Monetary columns are `TEXT`; timestamps are UTC RFC-3339 `TEXT`.

- **Migration `migrations/client/0005_cash_bank.sql` (`schema_version = 5`):**
  - `bank_accounts (id TEXT PRIMARY KEY, company_id TEXT NOT NULL, bank_acc_no TEXT NOT NULL, bank_name TEXT NOT NULL, currency_code TEXT NOT NULL, gl_account_code TEXT NOT NULL, overdraft_limit TEXT NOT NULL DEFAULT '0', is_active INTEGER NOT NULL DEFAULT 1, created_at TEXT NOT NULL, UNIQUE(company_id, bank_acc_no))`
  - `cash_vouchers (id TEXT PRIMARY KEY, company_id TEXT NOT NULL, kind TEXT NOT NULL, payment_method TEXT NOT NULL, bank_account_id TEXT REFERENCES bank_accounts(id), cash_account_code TEXT NOT NULL, counterpart_account_code TEXT NOT NULL, currency_code TEXT NOT NULL, orig_amount TEXT NOT NULL, fx_rate TEXT NOT NULL, amount_vnd TEXT NOT NULL, posting_date TEXT NOT NULL, period_year INTEGER NOT NULL, period_month INTEGER NOT NULL, description TEXT NOT NULL, supplier_tax_code TEXT, invoice_ref TEXT, vat_deductible INTEGER NOT NULL DEFAULT 1, cit_deductible INTEGER NOT NULL DEFAULT 1, compliance_reason TEXT, status TEXT NOT NULL, gl_voucher_id TEXT REFERENCES vouchers(id), voucher_number TEXT, maker_id TEXT NOT NULL, checker_id TEXT, voided_by TEXT, void_reason TEXT, created_at TEXT NOT NULL, posted_at TEXT, voided_at TEXT)`
  - Trigger `trg_cash_vouchers_no_delete`: `BEFORE DELETE ON cash_vouchers` -> `RAISE(ABORT, 'cash_vouchers are non-destructive')`.
  - Index `idx_cash_vouchers_supplier_day` on `(company_id, supplier_tax_code, posting_date, status)`.
  - `bank_statement_lines (id TEXT PRIMARY KEY, company_id TEXT NOT NULL, bank_account_id TEXT NOT NULL REFERENCES bank_accounts(id), tx_date TEXT NOT NULL, is_credit INTEGER NOT NULL, amount TEXT NOT NULL, description TEXT NOT NULL, reference TEXT, status TEXT NOT NULL DEFAULT 'UNMATCHED', matched_cash_voucher_id TEXT REFERENCES cash_vouchers(id), imported_at TEXT NOT NULL)`
  - Index `idx_bank_statement_lines_lookup` on `(company_id, bank_account_id, status, tx_date)`.
- **COA Seed Update:** `TT99_2025_COA` and `TT133_2016_COA` ensure `1331` (*Thuế GTGT được khấu trừ*) and `141` (*Tạm ứng*) are present alongside `1111`, `1121`, `131`, `331`, `5111`, `642`.

---

## 5. Operations & API

All endpoints require a valid server session (`Bearer <token>`) and per-company role resolution (`SystemAdmin` and unassigned users receive `403 FORBIDDEN`).

| Endpoint | Input | Validation Order | Error Mapping | Auth & SoD | Idempotency | Offline Sync |
|---|---|---|---|---|---|---|
| `POST /api/v1/companies/{id}/cash/bank-accounts` | `bank_acc_no, bank_name, currency_code, gl_account_code, overdraft_limit` | Session -> Tenant Role -> Non-empty fields -> COA exists -> `overdraft_limit >= 0` -> Unique `bank_acc_no` | `Validation->400`, `Conflict->409`, `Forbidden->403` | `ClientAccountant`, `ChiefAccountant` | Unique `(company_id, bank_acc_no)` | Online-only |
| `GET /api/v1/companies/{id}/cash/bank-accounts` | — | Session -> Tenant Role | `Forbidden->403` | Any assigned tenant role | Read-only | Online / snapshot |
| `GET /api/v1/companies/{id}/cash/balance?account_code=...` | `account_code` | Session -> Tenant Role -> COA exists | `Validation->400`, `NotFound->404`, `Forbidden->403` | Any assigned tenant role | Read-only | Online / snapshot |
| `POST /api/v1/companies/{id}/cash/vouchers` | `kind, bank_account_id?, cash_account_code, counterpart_account_code, currency_code, orig_amount, fx_rate, posting_date, description, supplier_tax_code?, invoice_ref?` | Session -> Tenant Role -> Date -> `CashVoucherLines` (`INV-CASH-02`) -> COA exists -> Bank account active/currency/GL match -> Preliminary `INV-CASH-04` | `InvalidVoucher->400`, `Conflict->409`, `Forbidden->403` | `JuniorDataEntry`, `ClientAccountant`, `ChiefAccountant` | New UUID per draft | Drafts allowed via `SPEC-SYNC-001` |
| `POST /api/v1/companies/{id}/cash/vouchers/{vid}/post` | — | Session -> Tenant Role -> `DRAFT` check -> SoD (`ADR-0006`) -> Open Period -> Bank active/currency -> `INV-CASH-03` balance -> `INV-CASH-04` compliance -> Gapless seq + GL post | `PeriodClosed->422`, `NegativeCashBalance->422`, `Forbidden->403`, `Conflict->409` | `ChiefAccountant` (or `ClientAccountant < threshold`), `Maker != Checker` | Reject if already `POSTED`/`VOIDED` (`409`) | Online-only |
| `POST /api/v1/companies/{id}/cash/vouchers/{vid}/void` | `reason` | Session -> Tenant Role -> `ChiefAccountant` -> `Maker != Checker` -> `POSTED` check -> Open Period -> Not reconciled (`409`) -> Non-empty `reason` | `PeriodClosed->422`, `Forbidden->403`, `Conflict->409`, `VoidMetadataMissing->400` | `ChiefAccountant`, `Maker != Checker` | Reject if already `VOIDED` (`409`) | Online-only |
| `POST /api/v1/companies/{id}/cash/bank-statements/import` | `bank_account_id, lines[]` | Session -> Tenant Role -> Bank account ownership -> Line dates & `amount > 0` -> Insert + `auto_match_statements` | `Validation->400`, `NotFound->404`, `Forbidden->403` | `JuniorDataEntry`, `ClientAccountant`, `ChiefAccountant` | New line IDs + deterministic match | Online-only |

---

## 6. Calculations & Worked Examples

1. **Negative Cash Prevention (`BR-CASH-001`):**
   - Company cash account `1111` has posted GL balance `3,000,000 VND`, `overdraft_limit = 0`. Attempting to post a `PC` voucher of `3,500,000 VND` yields `available = 3,000,000 < 3,500,000` -> `Err(NegativeCashBalance("1111"))` (`422`), transaction rolls back cleanly.
   - Bank account `1121` has balance `1,000,000 VND` and `overdraft_limit = 2,000,000 VND`. Posting `BN` of `2,500,000 VND` yields `available = 3,000,000 >= 2,500,000` -> `Ok(-1,500,000)`.
2. **Non-Cash 5,000,000 VND Threshold (`BR-CASH-002`):**
   - Single cash payment `PC` for `4,999,999 VND` (no prior same-day cash to supplier): `vat_deductible = true`, `cit_deductible = true`, `exceeds_threshold = false`.
   - Single cash payment `PC` for `5,000,000 VND`: `vat_deductible = false`, `cit_deductible = false`, `exceeds_threshold = true`, `reason_code = Some("CASH_SINGLE_GE_5M_VND")`.
   - Same-day/same-supplier cash payments: posted `PC` #1 = `2,500,000 VND` to MST `0301234567` on `2027-07-15`; posting `PC` #2 = `2,500,000 VND` to MST `0301234567` on `2027-07-15` gives `aggregated = 5,000,000 >= 5,000,000` -> `vat_deductible = false`, `cit_deductible = false`, `reason_code = Some("CASH_DAILY_AGGREGATE_GE_5M_VND")`.
   - Bank payment `BN` of `50,000,000 VND` or Cash Receipt `PT` of `10,000,000 VND`: `vat_deductible = true`, `cit_deductible = true`, `exceeds_threshold = false`.
3. **Bank Statement Auto-Matching (`BR-CASH-003`):**
   - Pass 1 (`ExactWithRef`): Statement line (`2027-07-15`, `11,000,000`, `is_credit=false`, `ref="UNC-001"`) matches posted `BN` (`2027-07-15`, `11,000,000`, `is_credit=false`, `ref="UNC-001"`).
   - Pass 2 (`ExactAmountAndDate`): Two unmatched statement lines both for (`2027-07-15`, `5,000,000`, `is_credit=true`, `ref=None`) and two matching `BC` vouchers -> bucket count `(2, 2) != (1, 1)` -> **skipped** (zero speculative guesses).

---

## 7. Test Plan (`TC-CASH-nnn`)

| Test ID | Kind | Verifies | Scenario & Expected Result |
|---|---|---|---|
| `TC-CASH-001` | `unit` | `BR-CASH-001`, `INV-CASH-03` | Exact balance `3M - 3M = 0` succeeds; `3M - 3.5M` fails with `NegativeCashBalance`; negative outflow/overdraft fails `NegativeAmount`; bank overdraft `1M + 2M limit - 2.5M = -1.5M` succeeds. |
| `TC-CASH-002` | `unit` | `BR-CASH-002`, `INV-CASH-04` | `4,999,999 VND` cash payment passes; `5,000,000 VND` fails VAT/CIT (`CASH_SINGLE_GE_5M_VND`); `2,500,000 + 2,500,000` same-day/same-supplier flags `CASH_DAILY_AGGREGATE_GE_5M_VND`; `PT`/`BC`/`BN` >= `5M` stay compliant. |
| `TC-CASH-003` | `unit` | `BR-CASH-002`, `INV-CASH-05` | Deferred payment `>= 5,000,000 VND` past `due_date` without non-cash proof returns `AdjustmentRequiredVatReduction`; on/before `due_date` or with proof returns `Compliant`. |
| `TC-CASH-004` | `unit` | `BR-CASH-003`, `INV-CASH-06` | `ExactWithRef` matches first; unique `(date, amount, is_credit)` matches `ExactAmountAndDate`; duplicate unreferenced buckets are skipped cleanly. |
| `TC-CASH-005` | `unit` | `INV-CASH-02` | `CashVoucherLines` validates distinct accounts, positive amounts/FX, half-up VND rounding, and emits balanced 2-line GL `Dr`/`Cr` entries. |
| `TC-CASH-006` | `int` | `INV-CASH-03`, `INV-CASH-07` | SQLite `SqliteCashUnitOfWork` rolls back `NegativeCashBalance` with zero `vouchers`, `cash_vouchers`, or `audit_logs` residue. |
| `TC-CASH-007` | `int` | `ADR-0006`, `INV-CASH-07` | `POST` enforces SoD (`Maker != Checker`), period lock (`422 PERIOD_CLOSED`), and atomic `cash_vouchers` + `vouchers` + `voucher_lines` + `audit_logs` commit. |
| `TC-CASH-008` | `int` | `BR-CASH-003`, `INV-CASH-07` | Voiding a reconciled `cash_voucher` returns `409 Conflict` (`CONFLICT`) and leaves both cash and GL vouchers `POSTED`. |
| `TC-CASH-009` | `iso` | `ADR-0009` | Multi-company `company_id` isolation across bank accounts, cash vouchers, and statement imports (`403 Forbidden` on cross-tenant access). |
| `TC-CASH-010` | `int` | `SPEC-CASH-001` §5 | Full HTTP API flow via `crates/api` and `apps/server` smoke test (`/cash/bank-accounts`, `/cash/vouchers`, `/post`, `/void`, `/balance`, `/bank-statements/import`). |

---

## 8. NFR Impact

- **Audit:** `CREATE_BANK_ACCOUNT`, `CREATE_CASH_VOUCHER`, `POST_CASH_VOUCHER`, `VOID_CASH_VOUCHER`, `IMPORT_BANK_STATEMENT`, and `MATCH_BANK_STATEMENT` insert into `audit_logs` inside the same `BEGIN IMMEDIATE` transaction (`AGENTS.md` §4.4), using server clock and server session `actor`.
- **Security & Isolation:** Parameterized SQL only; DB-per-client + `company_id` filtering on all cash/bank queries; `SystemAdmin` and unassigned users blocked (`403`).
- **Performance:** Single writer actor per client DB; balance computation queries indexed `POSTED` GL `voucher_lines`; same-day supplier cash aggregation uses `idx_cash_vouchers_supplier_day`.

---

## 9. Open Questions & Acceptance Checklist

- **Open Questions:**
  1. **Bank Overdraft Configuration (`04-module-cash.md` §12):** Resolved for Phase 4a via `bank_accounts.overdraft_limit` (`TEXT` `Decimal`, default `'0'`, configurable `>= 0` on `BankAccount` creation; physical cash `111*` strictly enforces `overdraft_limit = 0`).
  2. **Loan Interest & 30% EBITDA Cap (`BR-CASH-004`, `NĐ 255/2026/NĐ-CP`):** Deferred to Phase 4b / `SPEC-TAX-001` until explicit Given/When/Then ACs are finalized.
  3. **Owner Decision `#1` (SoD Threshold):** Confirmed in chat (`2026-12-07`), implemented identically to `SPEC-GL-001` via per-company `approval_threshold`.
- **Definition of Done ("Spec Approved" Gate):**
  - [x] `BR-CASH-001..003` and `INV-CASH-01..07` mapped to `TC-CASH-001..010`.
  - [x] `BR-CASH-004` explicitly scoped out and deferred.
  - [x] Reviewed & signed off (`Approved` for Phase 4a vertical slice).
