# BUGS: Demo Data & Application Findings

Tất cả 10 mục #1–#10 đã được giải quyết trong feature `specs/010-resolve-demo-bugs/` (`spec.md`, `plan.md`, `tasks.md`):

1. ~~Bảng lương đã chạy bất biến (`payroll_runs`)~~ -> **Đã xử lý (010):** Giữ bất biến `payroll_runs` và bổ sung `payroll_adjustments` (`0021_payroll_adjustments.sql`, `POST/GET /api/v1/payroll/adjustments`, tab `Điều chỉnh lương (Bù trừ)` trong `PayrollPage.tsx`).
2. ~~`VAT_REDUCED_RATE` chưa được code sử dụng~~ -> **Đã xử lý (010):** `validate_vat_rate_for_date()` trong `src/firm/policy_params.rs` kiểm tra mức 8% theo ngày chứng từ qua `trading/` (`mod.rs`, `purchase_invoice.rs`, `sales_return.rs`).
3. ~~`seed_demo_company` INSERT thẳng vào bảng~~ -> **Đã xử lý (010):** `src/bin/seed_demo_company.rs` gọi qua Actix HTTP API (`configure_routes`) sau bước bootstrap local DB.
4. ~~`POST /api/v1/trading/sales-returns` hardcode TK `521`~~ -> **Đã xử lý (010):** `src/trading/sales_return.rs` đọc `company_profile.regime_code` (`TT133_2016` -> `5111`, `TT99_2025` -> `521`); `demo_gate` PASS cả `0000000099` & `0000000133`.
5. ~~Sổ cái (`/general-ledger`) chỉ liệt kê 5 TK và báo trống~~ -> **Đã xử lý (010):** `GeneralLedgerPage.tsx` nối `setupApi.listAccounts()` & `glApi.generalLedger()`.
6. ~~Mua hàng (`/purchases`) hiện trạng thái trống~~ -> **Đã xử lý (010):** `list_trading_purchases` bao gồm cả `PURCHASE_INVOICE` (ghi chú nhỏ: hoá đơn nhiều dòng lặp `voucher.id` làm `rowKey` trên UI gây cảnh báo React duplicate-key).
7. ~~Nhật ký kiểm toán (`/audit`) hiện trạng thái trống~~ -> **Đã xử lý (010):** Thêm `GET /api/v1/ops/audit-logs` (`src/ops/mod.rs`) và nối `ClientAuditPage.tsx`.
8. ~~Xây lắp & Dịch vụ chưa có trên menu giao diện~~ -> **Đã xử lý (010):** Bật `enableConstruction`/`enableServices` trong `WorkspacePage.tsx` và nối `ConstructionProjectsPage.tsx` + `ServiceContractsPage.tsx` tới `/api/v1/construction/projects` & `/api/v1/services/contracts`.
9. ~~Tràn số KPI Dashboard & cắt chữ header ở `1280x800`~~ -> **Đã xử lý (010):** Responsive `<Col xs={24} sm={12} xl={6}>` + `fontSize: 20` trên Dashboard và `ellipsis`/`whiteSpace: 'nowrap'` trên header `AppShell.tsx`.
10. ~~Tab `Lưu chuyển Tiền tệ (Sắp có)` trong `/reports`~~ -> **Đã xử lý (010):** Nối `reportingApi.cashFlow()` (`GET /api/v1/reports/cash-flow`) hiển thị `B 03-DN` thật trong `FinancialStatementsPage.tsx`.
