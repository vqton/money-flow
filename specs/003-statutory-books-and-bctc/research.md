# Research: Chặn 1 — Statutory Books & BCTC Design Decisions

## 1. Opening Balances Persistence (`opening-balances`)
- **Decision:** Store opening balances as a balanced `POSTED` voucher via `post_voucher_in_tx` with `audit_logs.action = 'OPENING_BALANCES'` (no schema change, preserves `vouchers` immutability & triggers). Default `posting_date` to the earliest open period `start_date` when omitted, and default `idempotency_key` to `OPENING:<posting_date>` when omitted so existing frontend `{ rows }` payloads work out-of-the-box.

## 2. Non-Netting `131` / `331` on `B 01-DN`
- **Decision:** Compute per-partner net balances from `ar_ap_ledger` (`POSTED`/`REVERSED` vouchers with `posting_date <= cut_off`):
  - Customer `net > 0` → `131` (Asset); `net < 0` → `312` (`Người mua trả tiền trước ngắn hạn`, Liability).
  - Supplier `net > 0` → `311` (Liability); `net < 0` → `132` (`Trả trước cho người bán ngắn hạn`, Asset).
  - Any manual JV residual on `131*`/`331*` without `ar_ap_ledger` is folded into `131`/`312` or `311`/`132` so `total_assets == total_liabilities + total_equity` holds unconditionally.

## 3. `B 03-DN` Direct Method Cash Flow Allocation
- **Decision:** For every `POSTED`/`REVERSED` voucher in `[from_date, to_date]` touching `111*` or `112*`:
  - Compute `cash_delta = SUM(debit - credit)` across `111*`/`112*` lines.
  - Exclude pure internal cash/bank transfers (vouchers where all non-zero lines are `111*`/`112*`, where `cash_delta == 0`).
  - Allocate `cash_delta` proportionally across non-cash counterpart lines (`round_dp(4)` with exact remainder on last line) so `SUM(lines 01..40) == closing_cash - opening_cash` exactly!
