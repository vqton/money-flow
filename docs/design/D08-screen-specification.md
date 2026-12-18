# D08 — Screen Specification (Fields, Actions, Validations & States)

| Screen Group | Key Fields & Controls | Primary Actions | Mandatory Validations & States |
|---|---|---|---|
| `AUTH-001..002` | `username`, `password`, `new_password` | Đăng nhập, Đổi mật khẩu | Lockout banner on repeated failures; session-expired redirect |
| `FIRM-DASH-001`, `FIRM-CLI-001..002` | `mst` (10/13 digits), `name`, `regime`, `db_status` | Tiếp nhận KH, Mở Bàn làm việc, Tạm ngưng | Only `ACTIVE` clients can open Client Accounting Plane |
| `FIRM-ONB-001` | 5-step wizard: Legal/MST → Regime → DB Provision → Master/Opening → Activate | Lưu bước, Kiểm tra sẵn sàng, Kích hoạt | MST unique; DB health OK; Opening Balance `Nợ == Có` |
| `FIRM-OPS-001`, `FIRM-AUD-001`, `FIRM-SET-001` | `db_name`, `backup_path`, `audit_filters` | Kiểm tra kết nối, Sao lưu, Khôi phục | Restore requires explicit confirmation + MST/DB name match |
| `ACC-DASH-001` | Cash, AR, AP, Inventory KPIs; Pending Drafts | Quick-create Voucher/Invoice, Switch Period | Reflects active client & period only |
| `ACC-SET-001..005` | Company info, `accounting_regime`, `periods`, `accounts`, `opening_balances` | Tạo năm TC, Khóa/Mở kỳ, Lưu số dư | Closed period blocks posting/voiding (`422 PERIOD_CLOSED`) |
| `ACC-MDM-001..004` | `code`, `mst`, `name`, `uom`, `warehouse`, `bank_account` | Thêm, Sửa (Drawer), Nhập Excel | Prevent duplicate codes/MST; cannot delete used master data |
| `ACC-GL-001..006` | `voucher_no`, `voucher_date`, `posting_date`, `lines[]` (`debit`, `credit`, `amount`) | Lưu nháp, Ghi sổ, Ghi đảo, Khóa sổ | `lines.len >= 2`, `amount > 0`, `sum(Debit) == sum(Credit)`; posted is immutable |
| `ACC-CASH-001..004` | `cash_or_bank_account`, `counterparty`, `amount`, `statement_csv` | Lập Thu/Chi/Báo Có/Nợ, Đối chiếu | Same GL posting invariants + bank statement match status |
| `ACC-PUR-001..003`, `ACC-SAL-001..003` | `invoice_no`, `serial`, `invoice_date`, `items[]`, `vat_rate`, `auto_warehouse` | Lưu nháp, Ghi sổ, Trả hàng | Duplicate invoice check; auto-generates warehouse & GL entries |
| `ACC-ARAP-001..002` | `counterparty`, `aging_buckets`, `opening`, `incurred`, `paid`, `closing` | Xem chi tiết, In biên bản đối chiếu | Reconciles subledger 131/331 against GL |
| `ACC-INV-001..005` | `warehouse`, `item`, `qty`, `unit_cost`, `total_cost` | Nhập/Xuất/Chuyển, Kiểm kê, Tính giá BQGQ | Negative stock blocked by default; Inventory-to-GL 152/156 check |
| `ACC-TAX-001`, `ACC-REP-001` | `period`, `regime` (`TT99`/`TT133`), `vat_lists`, `financial_statements` | Lập báo cáo, Kiểm tra chéo, Xuất Excel/PDF | Cross-check `Tổng Tài sản == Tổng Nguồn vốn` & `133/3331` |
| `ACC-DOC-001`, `ACC-AUD-001`, `ACC-CON-001`, `ACC-SVC-001` | `file`, `linked_voucher`, `audit_log`, `project`, `contract` | Tải lên, Gắn CT, Xem nhật ký | `ACC-CON-001` & `ACC-SVC-001` hidden unless enabled in `ACC-SET-001` |
