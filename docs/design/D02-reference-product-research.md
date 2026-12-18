# D02 — Reference Product Research

**Research Date:** 2026-12-18  
**Methodology:** Publicly available official product documentation and feature guides (no live proprietary product access; unverified internals are not assumed).

## 1. Reference Products

### Reference A: MISA AMIS Kế toán
- **Official Starting Point:** `https://amis.misa.vn/`
- **Verified Capabilities:**
  - **Inventory (Phân hệ Kho):** Supports goods receipts (purchases, returns, surplus), goods issues (sales, production/construction, internal transfers, gifts), and stock counts. Supports weighted-average (periodic & moving), FIFO, and specific identification.
  - **Role Separation:** Supports Accountant vs. Storekeeper (Thủ kho) workflows with cross-reconciliation reports.
  - **Financial Statements:** Supports Circular 200/2014/TT-BTC, Circular 133/2016/TT-BTC, and Circular 99/2025/TT-BTC updates; automatic formula mapping from GL/subledgers to Balance Sheet, Income Statement, Cash Flow, and Notes; built-in cross-check warnings before submission.

### Reference B: FAST Accounting Online for Bookkeepers (FAO.BK)
- **Official Starting Point:** `https://www.fast.com.vn/` (and `faonline.vn`)
- **Verified Capabilities:**
  - **Multi-Database Service Provider Model:** Dedicated independent database per client company managed from one web application.
  - **Smart Copy / Onboarding:** Allows copying master data, tax report templates, and ledger structures from an existing client template to a new client.
  - **Focused Bookkeeping UI:** Streamlined relative to full enterprise ERP, prioritizing tax reports, statutory books, and fast voucher entry for SMEs.
  - **Security:** Multi-layer permissions by function, user group, and voucher status.

## 2. Reference Comparison Matrix

| Business Capability | MISA AMIS Kế toán | FAST FAO.BK | Proposed `accounting` Design |
|---|---|---|---|
| **Client/Company Switching** | Multi-branch / company switcher in header | Multi-database per client; dedicated service-provider switcher | Persistent top-bar Client Selector + `queryClient.clear()` on switch; Firm Control Plane separated from Client Plane |
| **Accounting Dashboard** | Role-based KPIs, cash/inventory/debt charts, warnings | Bookkeeper task & tax-focused overview | Two-plane dashboards: Firm Control (client readiness/health) vs. Client Workspace (period status, pending vouchers, reconciliation alerts) |
| **Voucher Entry** | Split header + line-item grid, keyboard shortcuts, draft/post | Fast bookkeeping entry optimized for tax & GL | Header + dynamic debit/credit line grid, real-time `Nợ = Có` validation, Draft/Posted/Reversed lifecycle |
| **Purchasing & Sales** | Full order → invoice → receipt/issue → payment | Streamlined invoice → receipt/issue → debt | Invoice-centric with linked goods receipt/issue and AR/AP settlement |
| **Inventory** | Multi-warehouse, 4 costing methods, storekeeper mode | Standard warehouse & costing | Multi-warehouse, weighted-average costing, negative-stock block, Inventory-to-GL reconciliation |
| **Cash & Bank** | Cash/bank receipts & payments, bank reconciliation | Cash/bank books & vouchers | Dedicated Cash & Bank receipts/payments, Cash Book, Bank Book, Bank Reconciliation |
| **Receivables / Payables** | Aging, customer/supplier statements, reconciliation | Debt tracking & statements | AR/AP aging, statements, debt reconciliation |
| **General Ledger** | General journal, GL, trial balance, period close | Statutory books & closing | General journal, GL, trial balance, period lock/unlock, closing |
| **Tax & Financial Statements** | VAT declarations, TT99/133/200 statements, cross-checks | Tax declarations & statutory reports | VAT purchase/sales lists, tax reconciliation, TT99/133 financial statements |
| **Work Monitoring** | Internal alerts & warnings | Multi-client bookkeeping status | Firm-level client readiness, DB health, and period-close status |
