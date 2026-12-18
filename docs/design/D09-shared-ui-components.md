# D09 — Shared UI Component Specification

| Component | Purpose | Key Props / Behavior | Applicable Screens |
|---|---|---|---|
| `AppShell` | Desktop-first 1440×900 frame (240px sidebar + 56px topbar) | Collapsible sidebar, responsive drawer <1024px | All `FIRM-*`, `ACC-*` |
| `ClientSelector` | Switch active client MST in top bar | Calls `queryClient.clear()`, warns if dirty form | All `ACC-*` |
| `PeriodSelector` | Switch active accounting period | Shows `Đang mở` (green) / `Đã khóa` (red lock icon) | All `ACC-*` |
| `DataGrid` | High-density server-paginated table | Sort, filter, right-aligned VND/Decimal, keyboard nav | All List & Report screens |
| `VoucherLineEditor` | Dynamic debit/credit line grid | Account, Counterparty, Debit, Credit, Description; live `Nợ = Có` | `ACC-GL-002`, `ACC-CASH-002`, `ACC-PUR-002`, `ACC-SAL-002` |
| `MoneyInput` | VND / Decimal input | Thousand separators, no float rounding, negative warning | All Form screens |
| `StatusBadge` | Semantic state indicator (icon + text + color) | `Nháp`, `Đã ghi sổ`, `Đã đảo`, `Đã hủy`, `Khóa sổ` | All List, Detail, Form |
| `AuditHistoryDrawer` | Read-only change & posting log | Timestamp, actor, action, reason | All Detail screens |
| `DocumentAttachment` | Upload/preview supporting PDF/images | Drag-drop, preview modal, link to voucher | `ACC-GL-003`, `ACC-DOC-001` |
