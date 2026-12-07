# Owner Decisions Checklist (Vincent)

> **Purpose:** Single-page tracker for open business decisions (`F2`), sorted by deadline.  
> **Policy:** Each item has a **Provisional Default** documented in its ADR so engineering is unblocked until the deadline. Tick `[x]` when finalized and update the linked ADR status from `Proposed` to `Accepted`.

| Done | Deadline | Decision | Provisional Default | Alternatives | Blocked Module(s) | ADR |
|---|---|---|---|---|---|---|
| [ ] | **`< 15/01/2027`** | **SoD Approval Threshold (`POST`/`VOID`)** | **Option A:** All `POST` & `VOID` via *Chief Accountant* (`approval_threshold = NULL`), `Maker != Checker`. | **Option B:** *Client-facing Accountant* self-posts below threshold (e.g. `50M VND`); `VOID` always requires *Chief Accountant*. | `P0-07`, `GL`, `CASH`, `PRACTICE` | [ADR-0006](adr/0006-sod-approval-threshold.md) |
| [ ] | **`< 15/01/2027`** | **Phase 1 Functional Currency** | **Option A:** `VND` functional currency only in Phase 1; schema stores `currency_code`, `orig_amount`, `fx_rate`, `amount_vnd` from Day 1 (`TT 99/2025 Đ4–6`). | **Option B:** Support non-`VND` functional currency + `Đ6.1` `VND` statutory FS translation in Phase 1. | `GL`, `CLOSE`, `MIG` | [ADR-0007](adr/0007-phase1-functional-currency.md) |
| [ ] | **`< 01/03/2027`** | **Tax-Agent E-Filing Signature** | **Option B:** Export `READY_TO_SIGN` HTKK/eTax XML for *Client Director* to sign/submit (`Signer` trait boundary; aligns with `Luật 108/2025 Đ40.5`). | **Option A:** Firm signs & submits as licensed *Đại lý thuế* (requires `≥ 2` certified consultants & USB Token/HSM integration). | `TAX`, `PRACTICE` | [ADR-0005](adr/0005-tax-agent-filing-signature.md) |
| [ ] | **`< 01/05/2027`** | **Pilot Clients (3–5) for `01/07/2027` Cutover** | **Framework:** Anonymized `PILOT-01..05` covering `TT 99/2025 × TT 133/2016` and `Trading × Services`, `0 VND` tie-out gate. | Confirm final 3–5 client slots offline before `01/05/2027` parallel run start. | `MIG` | [ADR-0008](adr/0008-pilot-client-selection.md), [PILOT_SELECTION.md](pilot/PILOT_SELECTION.md) |
