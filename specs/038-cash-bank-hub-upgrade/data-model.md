# Data Model: 038

No new tables.

## DTOs (`src/treasury/cash_hub.rs`)
- `TransferRequest`: `from_account`, `to_account` (`String`, ≠), `amount: Decimal` (`> 0`), `posting_date: NaiveDate`, `description: String`, `idempotency_key: String`.
- `TransferResponse`: `voucher: VoucherDto`, `replayed: bool`.
- `CashBookQuery`: `account: String`, `period_code: String`.
- `CashBookRowDto`: `voucher_id`, `voucher_number`, `posting_date`, `description`, `receipt: Decimal`, `payment: Decimal`, `balance: Decimal`.
- `CashBookDto`: `account`, `period_code`, `opening: Decimal`, `rows: Vec<CashBookRowDto>`, `closing: Decimal`.

## Rules
- Account must start with `111` or `112` and be active detail account.
- Running balance = opening + Σ(debit − credit) in order `posting_date, voucher_id`.
