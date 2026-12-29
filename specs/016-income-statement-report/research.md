# Research & Design Decisions: `016-income-statement-report`

## 1. Reuse Existing `IncomeStatementDto` + `prior_period` (Zero Backend Changes)
- **Decision:** Map all 16 statutory lines (`01`, `02`, `10`, `11`, `20`, `21`, `22`, `25`, `26`, `30`, `31`, `32`, `40`, `50`, `51`, `60`) directly from `IncomeStatementDto` and `IncomeStatementDto.prior_period` returned by `GET /api/v1/reports/income-statement?period_code=YYYY-MM`.
- **Rationale:** `src/reporting/mod.rs` already computes every statutory line and comparative `prior_period` using `rust_decimal::Decimal`.
- **Backward compatibility:** Make new DTO fields optional (`?: string`) in `frontend/src/api/client.ts` (`?? '0'`) so existing partial test mocks continue compiling cleanly.

## 2. Exact Scaled `BigInt` Arithmetic for Derived Lines (`40`, `50`)
- **Decision:** Add `addDecimalStrings(a, b)` and `subDecimalStrings(a, b)` in `frontend/src/pages/reporting/format.ts` using 4-decimal `BigInt` scaling (`10_000n`) to compute `Line 40 = other_income - other_expenses` and `Line 50 = operating_profit + Line 40`.
- **Rationale:** Satisfies Constitution I (Zero-Float Guarantee) and `GEMINI.md` Frontend Zero-Float Money rule.

## 3. Shared `Tham số`, `Nạp lại`, `Thuyết minh` Jump & Drill-Down Drawer
- **Decision:** Share `hideZeroRows`, `negativeInParens`, and `Nạp lại` (`void bsQuery.refetch(); void isQuery.refetch(); void notesQuery.refetch(); void cfQuery.refetch();`) across `B 01-DN` and `B 02-DN`, reuse `setActiveTab('notes')` for `VI.*` `Thuyết minh` links, and reuse the Drill-Down `<Drawer>` (generalized to `DrillLineState`: `{ code, name_vi, currentLabel, currentAmount, priorLabel, priorAmount, accountHint }`).
