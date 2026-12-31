# Research: 038

- **Decision**: Reuse `post_direct_cash_transaction` for direct mode. **Why**: backend exists, tested; UI only gap.
- **Decision**: Transfer via `post_voucher_in_tx` with 2 lines. **Why**: idempotency + period lock inherited.
- **Decision**: Cash book from `voucher_lines` join `vouchers` (`status IN ('POSTED','REVERSED')`), opening = sum before `start_date`. **Why**: reversal invariant nets to zero.
- **Decision**: KPIs computed client-side from list data via `addDecimalStrings`. **Why**: no new endpoint, zero float.
- **Rejected**: bank statement reconciliation (deferred), FX cash (deferred).
