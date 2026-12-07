# ADR-0005: Tax-Agent E-Filing Signature Boundary (`READY_TO_SIGN` & `Signer`)

**Date:** `2026-12-07`  
**Status:** Proposed (Provisional Default — Option B; Decision Deadline `< 01/03/2027`)  
**Owner:** Vincent  
**Blocked Module(s):** `TAX` (`10-module-tax.md`), `PRACTICE` (`13-module-practice.md`)

## Context
- `docs/brd/open-items.md` §2.2 asks whether the accounting service firm acts as a licensed **Tax Agent** (*Đại lý thuế*, directly signing and submitting tax returns on behalf of clients) or prepares XML/draft returns for *Client Director* to sign and submit.
- Under **Luật Quản lý thuế 108/2025/QH15, Điều 40.5.a & 40.5.c**, only an enterprise qualifying as a **Đại lý thuế** (employing at least **02 full-time qualified tax-procedure consultants**) may contractually perform tax registration, filing, tax payment, and finalisation *on behalf of* taxpayers. Additionally, **Điều 51** (adding **Điều 70a** to `Luật Kế toán 88/2015/QH13`) governs cross-provision of accounting services to micro-enterprises by tax-agent firms.
- `docs/brd/10-module-tax.md` §1 (*Out of Scope*) already scopes out direct automated submission to the General Department of Taxation portal due to on-premise internet constraints, specifying XML export for the accountant/client to sign and submit.

## Decision (Provisional Default: Option B)
1. **Phase 1–2 Default (Option B):** `money-flow` generates statutory tax returns, schedules, and **HTKK/eTax-compliant XML** in state `READY_TO_SIGN`, for the *Client Director* (or external signing tool) to sign and submit.
2. **Reversibility via Port/Trait Boundary:** Define a `Signer` trait (interface) in the `TAX` interface boundary (`SignRequest -> SignedPayload`). Option B implements `ManualXmlExportSigner` (transitions return to `READY_TO_SIGN`, logs export in `audit_logs`). If Vincent confirms Option A (firm holds *Đại lý thuế* license under `Luật 108/2025 Đ40.5`), Phase 2/3 can plug in `HsmOrUsbTokenSigner` and add `tax_agent_license_no` + consultant registry to `PRACTICE` without refactoring `TAX` calculation or XML generation.

## Consequences
- **Positive:** Zero legal exposure from unauthorized tax-agent signing; aligns with on-premise deployment (`10-module-tax.md` §1); clean `Signer` abstraction keeps Option A reversible before `01/03/2027`.
- **Negative / Risk:** If Option A is chosen after `01/03/2027`, USB Token/HSM driver integration and `PRACTICE` license-tracking UI add ~2–3 weeks to `TAX`/`PRACTICE` delivery.
