# ADR-0007: Phase 1 Functional Currency (`VND` Only, Schema-Ready for Multi-Currency)

**Date:** `2026-12-07`  
**Status:** Proposed (Provisional Default — Option A; Decision Deadline `< 15/01/2027`)  
**Owner:** Vincent  
**Blocked Module(s):** `GL` (`03-module-gl.md`), `CLOSE` (`12-module-close.md`), `MIG` (`15-module-mig.md`)

## Context
- `docs/brd/03-module-gl.md` §12 leaves open whether Phase 1 must support a non-`VND` **functional currency** (*đơn vị tiền tệ trong kế toán*) or only `VND` with foreign-currency transaction translation.
- Per **TT 99/2025/TT-BTC, Điều 4.1–4.4**, the default accounting currency is `VND`; an enterprise may select a foreign currency as its functional currency only if it primarily receives and pays in that currency under the criteria of **Điều 4.2–4.4**.
- Per **Điều 5.1–5.2**, changing functional currency is allowed only at the start of a new fiscal year upon material business change, using commercial-bank average transfer rates.
- Per **Điều 6.1**, even when an enterprise uses a foreign functional currency, its **statutory financial statements** published and submitted to Vietnamese authorities **must still be presented in `VND`**.

## Decision (Provisional Default: Option A)
1. **Phase 1 Default (Option A — `VND` Functional Currency):** `company.functional_currency` is constrained to `'VND'` in Phase 1 (`GL` validation rejects non-`VND` functional currency on company setup). Foreign-currency transactions (e.g. `USD`, `EUR` invoices/bank accounts) are supported by translating to `VND` at transaction/revaluation rates.
2. **Schema-Ready from Day 1 (Reversible):** All monetary voucher lines and ledger tables store:
   - `currency_code` (ISO 4217, e.g. `'VND'`, `'USD'`)
   - `orig_amount` (`Decimal` as `TEXT`)
   - `fx_rate` (`Decimal` as `TEXT`, `'1'` for `VND`)
   - `amount_vnd` (`Decimal` as `TEXT`)
   So supporting a foreign functional currency + statutory `VND` translation (`TT 99/2025 Đ6.1`) in Phase 2 requires **no breaking schema migration**, only relaxing the `VND` constraint and adding `Đ6` FS translation rules in `CLOSE`.

## Consequences
- **Positive:** Eliminates `TT 99/2025 Đ5–6` statutory FS dual-currency translation complexity from Phase 1 while keeping `GL`/`AP`/`AR`/`CASH` multi-currency transaction data lossless.
- **Negative / Risk:** If a pilot client has a non-`VND` functional currency (e.g., 100% USD FDI), Vincent must flag Option B before `15/01/2027` so `CLOSE` includes `Đ6` FS translation in Phase 1.
