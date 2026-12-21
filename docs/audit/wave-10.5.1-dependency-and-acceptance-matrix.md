# Wave 10.5.1 — Dependency Graph & Acceptance Matrix

## Dependency Graph

```mermaid
flowchart LR
    D03[D-03: Customers/Suppliers UI] --> W106[Wave 10.6: API Contract Alignment]
    W106 --> W107[Wave 10.7: DB Integrity & Period/Audit]
    W107 --> W108[Wave 10.8: Real HTTP/PG Tests]
    W108 --> W109[Wave 10.9: Trading-to-GL & AR/AP]
    D01[D-01: 7 Inventory Policies] --> W109
    D02[D-02: P&L Accounts 515/521/635/711/811/821] --> W109
```

## Wave Acceptance Matrix

| Wave | Prerequisites | Owner Decision Needed | Can Start Now? | Key Verification Commands |
|---|---|---|---|---|
| **10.6** | `main` @ `ec2b4d1` | `D-03` (**APPROVED**: split UI) | **Yes** | `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cd frontend; npm test; npm run build` |
| **10.7** | Wave 10.6 | None | After 10.6 | Above + migration apply & rollback (down-migration script or backup restore) on fresh synthetic PG DB |
| **10.8** | Wave 10.7 | None | After 10.7 | `cargo test --test <suite> -- --ignored` (2 consecutive idempotent runs) |
| **10.9** | Waves 10.6–10.8 | `D-01` (all 7) + `D-02` (**APPROVED**) | **After 10.6–10.8** | Full Rust + PG + Frontend + reconciliation & accountant review |

## Accounting Safety Invariants (All Waves Must Preserve)
1. `SUM(debit) == SUM(credit) > 0` for every posted voucher (`>=2` lines).
2. `rust_decimal::Decimal` + `NUMERIC(18,4)` exclusively (zero float).
3. Posted vouchers, lines, and audit logs are never physically deleted.
4. Corrections use controlled reversal/void with atomic `audit_logs`.
5. Closed periods reject posting/voiding (`422 PERIOD_CLOSED`).
6. Two-plane tenant isolation via `ActiveClient::resolve` + `queryClient.clear()`.
