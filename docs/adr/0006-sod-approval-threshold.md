# ADR-0006: Segregation of Duties (`SoD`) Approval Threshold (`POST` / `VOID`)

**Date:** `2026-12-07`  
**Status:** Accepted (`2026-12-07`, Approved by Vincent — Option A at Go-Live (`NULL`), phased per-client Option B `50M VND` after 2 clean closes; `VOID` always Chief Accountant)  
**Owner:** Vincent  
**Blocked Module(s):** `P0-07` (`auth.rs`), `GL` (`03-module-gl.md`), `CASH` (`04-module-cash.md`), `PRACTICE` (`13-module-practice.md`)

## Context
- `docs/brd/open-items.md` §2.3 asks whether **all** `POST` and `VOID` voucher operations must be approved by a *Chief Accountant* (Option A), or whether *Client-facing Accountants* may self-post below a VND materiality threshold (Option B).
- **Workload Reality:** Each *Client-facing Accountant* manages **~10 client companies** (`10-module-tax.md` §2, `09-module-pay.md` §2). Assuming ~150–300 vouchers/client/month, a 5-staff firm processes ~7,500–15,000 vouchers/month. Under Option A, *every* `POST` requires a second pair of eyes (*Chief Accountant* or designated Checker); under Option B (e.g., `50,000,000 VND` threshold), ~80–90% of routine low-value vouchers can be self-posted by the *Client-facing Accountant*, reserving *Chief Accountant* review for material transactions and all `VOID` operations.
- Regardless of threshold, the core SoD invariant **`Maker != Checker`** must hold whenever a two-step approval is triggered (`AGENTS.md` §3–4, [ADR-0003](0003-server-derived-identity.md)).

## Decision (Provisional Default: Option A)
1. **Default Configuration (Option A):** Every `company_id` has a configurable `approval_threshold: Option<Decimal>` (stored as `TEXT` in SQLite; **`NULL` = all `POST` and `VOID` require *Chief Accountant* approval**).
2. **Single Domain Check:** Enforce one domain specification function (`requires_chief_approval(voucher_amount, op_type, company.approval_threshold) -> bool`) in the domain/application layer:
   - `VOID` **always** returns `true` (every reversal/void requires *Chief Accountant* approval).
   - `POST` returns `true` if `approval_threshold` is `None` (`NULL`), or if `voucher_amount >= threshold`.
   - Whenever approval is required, `checker_id != maker_id` is strictly enforced using server-derived JWT identity ([ADR-0003](0003-server-derived-identity.md)).

## Consequences
- **Positive:** Option A (`NULL` default) maximizes audit safety from Day 1; switching a client or the firm to Option B before or after `15/01/2027` is a configuration change (`approval_threshold = 50000000`), not a code rewrite.
- **Negative / Risk:** Under Option A, *Chief Accountant* review queue may bottleneck at month-end across ~10 clients/staff; mitigated by batch-review UI in `PRACTICE` or setting a per-client threshold once Vincent confirms Option B.
