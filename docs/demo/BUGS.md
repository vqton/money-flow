# BUGS: Demo Data & Application Findings

Ghi nhận các lỗi/hạn chế phát hiện trong quá trình chạy loop (không tự sửa ngoài phạm vi mục 1-5):

1. **Bảng lương đã chạy bất biến (`payroll_runs`):** Mỗi kỳ chỉ có 1 `payroll_runs`, bảng bất biến nên kỳ đã tính sai theo biểu cũ không tự tính lại được. Cần chủ dự án quyết định cơ chế điều chỉnh/bù trừ.
2. **`VAT_REDUCED_RATE` chưa được code sử dụng:** Tham số `VAT_REDUCED_RATE` (hết hạn 31/12/2026) đã được lưu trong `statutory_policy_params` nhưng logic nghiệp vụ chưa đọc tham số này.
3. **`seed_demo_company` INSERT thẳng vào bảng:** `src/bin/seed_demo_company.rs` ghi dữ liệu nghiệp vụ trực tiếp bằng SQL `INSERT` thay vì gọi qua HTTP API.
4. **`POST /api/v1/trading/sales-returns` hardcode TK `521` (không hỗ trợ `TT133_2016`):** `src/trading/sales_return.rs` ghi cứng `521` (hàng bán bị trả lại) nên khi chạy trên công ty `TT133_2016` (không có TK `521`, hạch toán giảm trực tiếp `5111`) trả về `422 inactive or missing account_code: 521`.
5. **Sổ cái (`/general-ledger`) chỉ liệt kê 5 TK (`111`, `112`, `131`, `156`, `331`) và báo trống:** Trong kỳ `2026-09` tất cả 5 lựa chọn đều hiện `"Chưa có phát sinh cho TK <X> trong kỳ"`, dù Bảng cân đối tài khoản & B09-DN có phát sinh trên `1111`, `1121`, `1122`, `131`, `156`, `331`.
6. **Mua hàng (`/purchases`) hiện trạng thái trống:** Hiển thị `"Chưa có chứng từ mua hàng."` dù DB đã seed các hoá đơn mua (`POST /api/v1/trading/purchase-invoices`).
7. **Nhật ký kiểm toán (`/audit`) hiện trạng thái trống:** Hiển thị `"Chưa có nhật ký thao tác trong kỳ."` dù có 296 chứng từ và nhiều thao tác ghi sổ.
8. **Xây lắp & Dịch vụ chưa có trên menu giao diện:** Backend đã có `/api/v1/construction/projects`, `/api/v1/services/contracts` và dữ liệu demo (`DA-2026-01`, `HD-DV-2026-01`), nhưng frontend chưa có mục điều hướng.
9. **Tràn số KPI Dashboard & cắt chữ header ở `1280x800`:** Số tiền lớn ở 4 thẻ KPI hơi tràn mép phải card, và header bọc/cắt nhãn `Quản trị viên (Dev)`.
10. **Tab `Lưu chuyển Tiền tệ (Sắp có)` trong `/reports`:** Hiện đang là placeholder chưa nối dữ liệu.
