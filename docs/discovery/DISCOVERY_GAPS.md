> **Superseded by [docs/BASELINE.md](../BASELINE.md) (state as of 2026-12-07).**

# Discovery Gaps & Risks (`money-flow`)

**Updated:** `2026-12-07` (Post Clean-Restart Decision `D11` / `ADR-0004`)

---

## P0 — Critical

1. **All 13 BRD Modules Pending Implementation (`docs/ROADMAP.md`):**
   - Clean restart from BRD (`legacy/backend-bd7c642` archived). Modules `P0-07`, `GL`, `CASH`, `INV`, `AP`, `AR`, `FA`, `PAY`, `TAX`, `COST`, `CLOSE`, `PRACTICE`, `NFR`, `MIG` are scheduled in `docs/ROADMAP.md`.

---

## P1 — High

2. **Missing Base Provision Circular (`TT 48/2019/TT-BTC`):**
   - `docs/brd/Official_text/01-accounting/` contains amending `TT 24/2022/TT-BTC`, but lacks the base `TT 48/2019/TT-BTC` text (`docs/brd/open-items.md` — **Deferred**).
3. **Server-Derived Identity Constraint (`ADR-0003`):**
   - Enforcing JWT-derived `created_by`/`actor` in `src/auth.rs` is scheduled first as `P0-07` in `docs/ROADMAP.md`.

---

## P2 — Medium

4. **Remaining Minor Legal Texts Not Yet Attached (`docs/brd/open-items.md` — Deferred):**
   - `Luật BHYT`, implementing Decree for `Luật TNCN 109/2025/QH15`, `VPHC` administrative penalty decrees, and text-layer `NQ 353/NQ-CP` (`06/11/2026`).

---

## P3 — Low

5. **Open Business Decisions (`docs/CONFLICT_RESOLUTION.md` §2 — Needs Vincent):**
   - Tax-agent signing vs. client self-submission, SoD materiality thresholds, functional currency in Phase 1 vs. Phase 2, and pilot client list for `01/07/2027` cutover.
