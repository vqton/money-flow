# D06 — User Journeys and Workflow Diagrams

## Journey A — First-Time Client Setup (Onboarding)
```mermaid
flowchart LR
    A[AUTH-001: Đăng nhập] --> B[FIRM-DASH-001: Tổng quan]
    B --> C[FIRM-ONB-001: Tiếp nhận KH]
    C -->|1. MST + Pháp lý| D[2. Chế độ KT TT99/133]
    D -->|3. Cấp phát DB| E[4. Khởi tạo Danh mục & Số dư]
    E -->|5. Kiểm tra sẵn sàng| F[FIRM-CLI-002: Kích hoạt KH]
```
- **Validations:** MST format unique; DB connection health check pass; Opening Balance `Tổng Nợ == Tổng Có` before activation.

## Journey B — Daily Accounting Work
```mermaid
flowchart LR
    A[FIRM-DASH-001] -->|Chọn KH| B[ACC-DASH-001: Bàn làm việc]
    B -->|Chọn Kỳ KT| C[ACC-GL-002 / ACC-PUR-002 / ACC-SAL-002]
    C -->|Lưu nháp| D[Trạng thái: Nháp]
    D -->|Kiểm tra Nợ=Có & Kỳ mở| E[Ghi sổ: Đã ghi sổ]
```
- **Exception Paths:** Closed period → `422 PERIOD_CLOSED` banner; Unbalanced lines → inline error, Post button disabled.

## Journey C — Purchase to Accounting (Trading)
`ACC-MDM-001 (NCC)` → `ACC-PUR-002 (Hóa đơn Mua)` → `ACC-INV-002 (Phiếu Nhập kho)` → `ACC-GL-003 (Bút toán Nợ 156,133 / Có 331)` → `ACC-ARAP-001 (Công nợ Phải trả)` → `ACC-CASH-002 (Phiếu Chi / Báo Nợ)` → `ACC-INV-004 (Đối chiếu)`.

## Journey D — Sales to Accounting (Trading)
`ACC-MDM-001 (KH)` → `ACC-SAL-002 (Hóa đơn Bán)` → `ACC-INV-002 (Phiếu Xuất kho - Giá vốn BQGQ)` → `ACC-GL-003 (Doanh thu 511,3331 & Giá vốn 632/156)` → `ACC-ARAP-001 (Phải thu 131)` → `ACC-CASH-002 (Phiếu Thu / Báo Có)`.

## Journey E — Inventory Management
`ACC-MDM-003 (Kho)` → `ACC-INV-002 (Nhập/Xuất/Chuyển)` → `ACC-INV-003 (Kiểm kê)` → `ACC-INV-004 (Tính giá Bình quân gia quyền & Đối chiếu Kho-Sổ cái)` → `ACC-INV-005 (Thẻ kho)`.
- **Negative Stock:** Blocked by default on issue/transfer if `Tồn kho < SL xuất`.

## Journey F — Month-End Closing
`ACC-SET-002 (Kỳ KT)` → `ACC-GL-001 (Kiểm tra chứng từ Nháp)` → `ACC-INV-004 (Tính giá & Đối chiếu Kho)` → `ACC-ARAP-001 (Đối chiếu Công nợ)` → `ACC-TAX-001 (Đối chiếu Thuế GTGT)` → `ACC-GL-005 (Bảng CĐTK)` → `ACC-REP-001 (BCTC)` → `ACC-GL-006 (Kết chuyển & Khóa sổ)`.

## Journey G — Tax & Financial Reporting
`ACC-DASH-001` → `ACC-TAX-001 / ACC-REP-001` → Chọn Kỳ → Kiểm tra hợp lệ → Xem trước → Xuất Excel/PDF/In.

## Journey H — Error Correction (Immutable Posted History)
`ACC-GL-001 (Tìm chứng từ)` → `ACC-GL-003 (Xem chi tiết Đã ghi sổ)` → `Ghi đảo (Reverse)` hoặc `Lập chứng từ điều chỉnh` → `ACC-INV-004 (Tính lại giá nếu liên quan kho)` → `ACC-AUD-001 (Lưu vết Audit)`.
