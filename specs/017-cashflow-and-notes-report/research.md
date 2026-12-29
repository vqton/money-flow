# Research & Design Decisions: `017-cashflow-and-notes-report`

## 1. Decompose `CashFlowTab.tsx` & `FinancialNotesTab.tsx`
- **Decision:** Extract `frontend/src/pages/reporting/CashFlowTab.tsx` and `frontend/src/pages/reporting/FinancialNotesTab.tsx` from `FinancialStatementsPage.tsx`.
- **Rationale:** `FinancialStatementsPage.tsx` has grown past 800 lines across `015` and `016`. Extracting `CashFlowTab` and `FinancialNotesTab` enforces Single Responsibility, keeps all reporting files under 500 lines, and makes each tab cleanly testable.

## 2. `B 03-DN` / `B03-DNN` Structured Cash Flow Layout
- **Decision:** Export `buildCashFlowRows(data: CashFlowStatementDto, hideZeroRows: boolean)` in `CashFlowTab.tsx` organizing `data.lines` into `I. Lưu chuyển tiền từ HĐKD` (`01`–`20`), `II. Lưu chuyển tiền từ HĐĐT` (`21`–`30`), `III. Lưu chuyển tiền từ HĐTC` (`31`–`40`), and summary (`50`, `60`, `61`, `70`), with `is_total` bolding on `20`, `30`, `40`, `50`, `60`, `70`, `V.01` `Thuyết minh` jump on `60`/`70`, `formatReportAmount(..., negativeInParens)`, and clickable amount drill-down into `FinancialStatementsPage`'s shared `Drawer`.
- **Rationale:** Consumes existing `CashFlowStatementDto` (`lines`, `operating_cash_flow`, `investing_cash_flow`, `financing_cash_flow`, `net_cash_flow`, `opening_cash`, `closing_cash`, `is_reconciled`) with zero backend changes.

## 3. `B 09-DN` / `B09-DNN` Multi-Section Notes Layout
- **Decision:** Render `FinancialNotesTab.tsx` using AntD `<Collapse>` with expand/collapse-all toggle and quick-jump anchor buttons (`I & II`, `V.01`, `V.04`, `V.08`, `V.17`, `V.25`, `VI`), exposing every field of `FinancialNotesDto`:
  - `company`: `legal_name`, `company_id`, `regime_code`, `fiscal_year_start_month`, `functional_currency`
  - `cash_breakdown` (`V.01`), `inventory_summary` (`V.04` — `sku`, `name`, `qty_on_hand`, `total_value`), `fixed_assets` (`V.08`), `taxes` (`V.17`), `equity` (`V.25`)
  - `pnl_breakdown` (`VI` — `revenue`, `cogs`, `gross_profit`, `operating_expenses`, `net_profit`)
- **Rationale:** Surfaces `company`, `inventory_summary`, and `pnl_breakdown` that were previously omitted from the UI, matching the `V.01`/`V.04`/`V.08`/`V.17`/`V.25`/`VI.*` cross-references on `B 01-DN`, `B 02-DN`, and `B 03-DN`.
