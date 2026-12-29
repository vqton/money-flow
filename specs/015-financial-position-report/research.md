# Research & Design Decisions: `015-financial-position-report`

## 1. Reuse Existing `BalanceSheetDto.lines` (Zero Backend Changes)
- **Decision:** Render `bsQuery.data.lines` (`BalanceSheetLineDto[]`: `code`, `name_vi`, `opening_amount`, `closing_amount`) returned by `GET /api/v1/reports/balance-sheet?as_of=YYYY-MM-DD`, removing the hardcoded 3-row summary array in `FinancialStatementsPage.tsx`.
- **Rationale:** `src/reporting/b01_dn.rs` already computes all statutory `TT99_2025` (`B 01-DN`) and `TT133_2016` (`B01a-DNN`) lines with exact `Decimal` opening and closing balances (`fiscal_year_start` and `as_of`).
- **Alternatives considered:** Adding a new backend endpoint — rejected as unnecessary duplication.

## 2. Hierarchy, Totals, and `Thuyết minh` Mapping
- **Decision:** Provide a pure helper `getBsLineMeta(code: string)` in `FinancialStatementsPage.tsx` (or `reporting/format.ts`) returning:
  - `level: 0 | 1 | 2` and `isTotal: boolean` (e.g., `100`, `200`, `270`, `300`, `400`, `440` at level 0 bold; `110`, `130`, `140`, `210`, `220`, `310`, `330`, `410` at level 1 bold; detail lines at level 2 indented).
  - `noteRef?: string` (`V.01`, `V.03`, `V.04`, `V.08`, `V.16`, `V.17`, `V.25`, etc.) for clickable jump to the `notes` (`B 09-DN`) tab.
  - `accountHint?: string` (e.g. `111, 112` for `110`/`111`, `131` for `131`, `151..158` for `140`, `331` for `311`, `333` for `313`, `411` for `411`, `421` for `421`) displayed in the drill-down `Drawer` with a direct jump to General Ledger (`ACC-GL-004`).

## 3. Zero-Float Negative Parentheses & Zero-Line Filtering
- **Decision:**
  - `formatReportAmount(value, negativeInParens)`: uses `formatVnd(value)` on string decimals; when `negativeInParens` is enabled and `value` starts with `'-'`, renders `(${formatVnd(value.slice(1))})` instead of `-${...}`.
  - `isZeroDecimal(value)`: checks `!/[1-9]/.test(String(value ?? '0'))` (strictly string-based, never `Number(value) === 0`).
  - When `hideZeroRows` is enabled, keep all `isTotal` rows (`100`, `200`, `270`, `300`, `400`, `440`, etc.) and any row where `!isZeroDecimal(opening_amount) || !isZeroDecimal(closing_amount)`.

## 4. Parameters Modal, Reload, Print & Unified Export
- **Decision:**
  - `Tham số` modal controls `asOfOverride` (`YYYY-MM-DD`), `hideZeroRows` (`boolean`), and `negativeInParens` (`boolean`, default `true`).
  - `Nạp lại` calls `bsQuery.refetch()`.
  - `Xuất khẩu` `<Dropdown>` groups `Xuất B 01-DN / B01a-DNN (.xlsx)`, `Xuất B 02-DN / B02-DNN (.xlsx)`, `Xuất B 03-DN (.xlsx)`, and `Xuất XML HTKK BCTC` (disabled when `!bsQuery.data?.is_balanced`).
  - `In` button invokes `window.print()` with clean print styling.
