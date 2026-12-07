# Owner Decisions Checklist (Vincent)

> **Purpose:** Single-page tracker for open business decisions (`F2`), sorted by deadline.  
> **Status:** All 4 decisions **Approved by Vincent on `2026-12-07`** (Principal CFO review); linked ADRs promoted to `Accepted`.

| Done | Deadline | Decision | Approved Decision | Alternatives (Deferred / Configurable) | Unblocked Module(s) | ADR |
|---|---|---|---|---|---|---|
| [x] | **`< 15/01/2027`** | **SoD Approval Threshold (`POST`/`VOID`)** | **Option A at Go-Live (`NULL` = all `POST` & `VOID` via *Chief Accountant*), then phase in Option B (`50,000,000 VND`) per `company_id` after 2 clean closed months; `VOID` always *Chief Accountant*.** | Per-client `approval_threshold` config (`TEXT` `Decimal` / `NULL`). | `P0-07`, `GL`, `CASH`, `PRACTICE` | [ADR-0006](adr/0006-sod-approval-threshold.md) |
| [x] | **`< 15/01/2027`** | **Phase 1 Functional Currency** | **Option A:** `VND` functional currency only in Phase 1; schema stores `currency_code`, `orig_amount`, `fx_rate`, `amount_vnd` from Day 1 (`TT 99/2025 Đ4–6`). | **Option B:** Support non-`VND` functional currency + `Đ6.1` `VND` statutory FS translation in Phase 2 (or Phase 1 only if a pilot legally keeps USD books). | `GL`, `CLOSE`, `MIG` | [ADR-0007](adr/0007-phase1-functional-currency.md) |
| [x] | **`< 01/03/2027`** | **Tax-Agent E-Filing Signature** | **Option B:** Export `READY_TO_SIGN` HTKK/eTax XML for *Client Director* to sign/submit (`Signer` trait boundary; aligns with `Luật 108/2025 Đ40.5`). | **Option A:** Firm signs & submits as licensed *Đại lý thuế* (pluggable later via `Signer` if licensed). | `TAX`, `PRACTICE` | [ADR-0005](adr/0005-tax-agent-filing-signature.md) |
| [x] | **`< 01/05/2027`** | **Pilot Clients (3–5) for `01/07/2027` Cutover** | **Approved Framework:** Anonymized `PILOT-01..04` (target 4 slots locked offline by `01/04/2027`) covering `TT 99/2025 × TT 133/2016` and `Trading × Services`, hard `0 VND` tie-out gate on `25/06/2027`. | Optional 5th slot (`PILOT-05`) if capacity allows. | `MIG` | [ADR-0008](adr/0008-pilot-client-selection.md), [PILOT_SELECTION.md](pilot/PILOT_SELECTION.md) |
