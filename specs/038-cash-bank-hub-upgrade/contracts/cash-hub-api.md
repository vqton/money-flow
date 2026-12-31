# Contracts: 038

## `POST /api/v1/treasury/cash/transfers`
- `201` new · `200` replay · `401` unauth · `422` same account / amount ≤ 0 / non-cash-bank account / period closed.

## `GET /api/v1/treasury/cash/book?account=1111&period_code=2026-12`
- `200` `CashBookDto` · `401` · `404` unknown period · `422` non-cash/bank account.
