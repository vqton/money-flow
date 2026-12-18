# D10 — Screen-to-Business Traceability

| Business Capability | Business Process | Screen IDs | Data Required | Validation | Report / Output |
|---|---|---|---|---|---|
| Firm Management | Client Onboarding & Activation | `FIRM-DASH-001`, `FIRM-CLI-001..002`, `FIRM-ONB-001` | MST, Legal Info, Regime, DB | Unique MST, DB Health, Opening `Nợ=Có` | Active Client DB |
| Accounting Setup | Regime, Periods, CoA, Opening | `ACC-SET-001..005` | Regime, Fiscal Year, CoA | Balanced Opening, Open Period | Ready Client Ledger |
| Master Data | Partners, Items, Warehouses | `ACC-MDM-001..004` | MST, Item Code, UOM, Warehouse | Unique codes | Master Data Lists |
| Core Accounting | Voucher Entry, Post, Reverse, Close | `ACC-GL-001..006` | Header, Debit/Credit Lines | `Nợ = Có > 0`, Open Period | GL, Journal, Trial Balance |
| Cash & Bank | Receipts, Payments, Bank Recon | `ACC-CASH-001..004` | Cash/Bank Account, Amount | `Nợ = Có`, Open Period | Cash Book, Bank Book |
| Trading (Purchase/Sale) | Invoices, Returns, AR/AP | `ACC-PUR-001..003`, `ACC-SAL-001..003`, `ACC-ARAP-001..002` | Partner, Items, VAT, Warehouse | Duplicate Invoice, Stock | VAT Lists, Aging |
| Inventory | Movements, Count, Weighted-Avg | `ACC-INV-001..005` | Warehouse, Item, Qty, Cost | No Negative Stock | Inventory Card, GL Recon |
| Tax & Reporting | VAT & Financial Statements | `ACC-TAX-001`, `ACC-REP-001` | Period, GL & Subledger | `TS == NV`, Tax Recon | 01/GTGT, BCTC (TT99/133) |
| Ops & Audit | Backup, Docs, Audit Trail | `FIRM-OPS-001`, `FIRM-AUD-001`, `ACC-DOC-001`, `ACC-AUD-001` | Files, DBs, Audit Events | Auth & Confirmation | Audit Log, Backups |

**Gap Analysis:** All core Vietnamese accounting workflows (Onboarding → Setup → Daily Trading/GL → Reconciliation → Tax/BCTC → Period Close) have 100% screen coverage. No orphaned screens or uncovered P0 processes.
