# Wave 3 Implementation Plan: Trading, Cash & Reporting

**Goal:** Implement P0 Cash/Bank (`ACC-CASH-001..002`), Purchasing (`ACC-PUR-001..002`), Sales (`ACC-SAL-001..002`), Inventory (`ACC-INV-001..002`, `ACC-INV-004`), AR/AP (`ACC-ARAP-001`), Tax (`ACC-TAX-001`), and Financial Statements (`ACC-REP-001`) in `frontend/`.

## Tasks

1. **Navigation Update (`AppShell.tsx`, `WorkspacePage.tsx`)**
   - Add `Tiền mặt & NH`, `Mua hàng`, `Bán hàng`, `Kho`, `Công nợ`, `Thuế & BCTC` menu items in `AppShell.tsx`.

2. **Cash & Bank (`frontend/src/pages/cash/`)**
   - `CashBankListPage.tsx` (`ACC-CASH-001`): Filter & list Cash/Bank receipts and payments.
   - `CashBankFormPage.tsx` (`ACC-CASH-002`): Receipt/Payment/Credit/Debit voucher form.

3. **Purchasing & Sales (`frontend/src/pages/trading/`)**
   - `PurchaseListPage.tsx` (`ACC-PUR-001`) & `PurchaseFormPage.tsx` (`ACC-PUR-002`): Purchase invoices with VAT & auto-warehouse receipt toggle.
   - `SalesListPage.tsx` (`ACC-SAL-001`) & `SalesFormPage.tsx` (`ACC-SAL-002`): Sales invoices with VAT & auto-warehouse issue toggle.

4. **Inventory (`frontend/src/pages/inventory/`)**
   - `InventoryListPage.tsx` (`ACC-INV-001`) & `InventoryFormPage.tsx` (`ACC-INV-002`): Goods Receipt / Issue / Transfer with negative-stock block check.
   - `InventoryValuationPage.tsx` (`ACC-INV-004`): Weighted-average cost calculation & Inventory-to-GL (`156`) reconciliation panel.

5. **AR/AP, Tax & Financial Statements (`frontend/src/pages/reporting/`)**
   - `ArApSummaryPage.tsx` (`ACC-ARAP-001`): AR (`131`) & AP (`331`) aging & summary tabs.
   - `VatDeclarationPage.tsx` (`ACC-TAX-001`): VAT Purchase/Sales lists & `01/GTGT` summary.
   - `FinancialStatementsPage.tsx` (`ACC-REP-001`): TT99/TT133 Balance Sheet, Income Statement, Cash Flow tabs + `Tổng Tài sản == Tổng Nguồn vốn` check.

6. **Verification**
   - Vitest unit test for weighted-average cost calculation & negative-stock check.
   - Run `npm test` and `npm run build` in `frontend/`.
   - Run `/requesting-code-review` before `git sync`.
