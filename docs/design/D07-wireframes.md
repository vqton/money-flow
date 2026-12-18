# D07 — Low-Fidelity Wireframes (All 47 Screens)

**Baseline Viewport:** 1440 × 900 (Desktop-first; sidebar 240px, topbar 56px).  
**States:** Every List/Report screen supports `Loading` (skeleton), `Empty` (CTA), and `Error` (retry banner); every Form supports `Dirty-state guard` and `Validation summary`.

---

## 1. Shared Application Frame (`AppShell`)
```text
+----------------------------------------------------------------------------------+
| [Logo: accounting] | KH: [MST 0312345678 - Cty TNHH Minh Phát v] | Kỳ: [12/2026 Mở v] | [TT99] | [Owner v] |
+--------------------+-------------------------------------------------------------+
| SIDEBAR (240px)    | Breadcrumb: Trang chủ > Phân hệ > Màn hình                  |
| - Tổng quan        | [Page Title]                        [Primary Action] [...]  |
| - Chứng từ & Sổ    |-------------------------------------------------------------|
| - Tiền mặt & NH    |                                                             |
| - Mua hàng         |                 MAIN CONTENT AREA                           |
| - Bán hàng         |                                                             |
| - Kho              |                                                             |
| - Công nợ          |                                                             |
| - Thuế & BCTC      |                                                             |
| - Danh mục         |                                                             |
| - Thiết lập        |                                                             |
+--------------------+-------------------------------------------------------------+
```

---

## 2. Authentication & Entry (`AUTH-*`)

### `AUTH-001` — Đăng nhập (Login)
```text
+--------------------------------------------------+
|            [accounting - Dịch vụ Kế toán]        |
|  Tên đăng nhập: [ owner                       ]  |
|  Mật khẩu:      [ ••••••••••••                ]  |
|  [ ] Ghi nhớ phiên đăng nhập                     |
|  [              ĐĂNG NHẬP                     ]  |
|  (Lỗi: Sai tên đăng nhập hoặc mật khẩu / Khóa)   |
+--------------------------------------------------+
```

### `AUTH-002` — Hồ sơ & Đổi mật khẩu
```text
[AppShell] > Hồ sơ cá nhân
+--------------------------------------------------+
| Tên hiển thị: [Kế toán trưởng]   Vai trò: Owner  |
| Mật khẩu cũ:  [••••••••]                         |
| Mật khẩu mới: [••••••••]  Xác nhận: [••••••••]   |
| [Lưu thay đổi]                                   |
+--------------------------------------------------+
```

---

## 3. Firm Control Plane (`FIRM-*`)

### `FIRM-DASH-001` — Tổng quan Văn phòng (Firm Dashboard)
```text
[AppShell: Firm Mode] > Tổng quan Văn phòng
+--------------------+--------------------+--------------------+--------------------+
| Tổng KH: 12        | Đang hoạt động: 10 | Chờ hoàn tất: 2    | Cảnh báo DB: 0     |
+--------------------+--------------------+--------------------+--------------------+
| KH cần xử lý kỳ 12/2026 (Chứng từ nháp / Chưa khóa sổ / Lệch kho)               |
| MST        | Tên công ty          | Kỳ hiện tại | Chưa ghi sổ | Trạng thái | Mở |
| 0312345678 | Cty TNHH Minh Phát   | 12/2026     | 3           | Đang mở    | -> |
| 0109876543 | Cty CP Xây dựng An   | 12/2026     | 0           | Đã khóa    | -> |
+----------------------------------------------------------------------------------+
```

### `FIRM-CLI-001` — Danh sách Khách hàng
```text
[AppShell: Firm Mode] > Khách hàng                     [+ Tiếp nhận Khách hàng mới]
Filter: [Tìm MST / Tên...] [Trạng thái: Tất cả v] [Chế độ: Tất cả v] [Ngành: Tất cả v]
+------------+------------------------+----------+----------+------------+-----------+
| MST        | Tên doanh nghiệp       | Chế độ   | Ngành    | CSDL       | Hành động |
+------------+------------------------+----------+----------+------------+-----------+
| 0312345678 | Cty TNHH Minh Phát     | TT99     | Thương mại| Sẵn sàng  | [Mở] [Sửa]|
+------------+------------------------+----------+----------+------------+-----------+
Pagination: < 1 2 > (20/trang)
```

### `FIRM-CLI-002` — Chi tiết Khách hàng
```text
[AppShell: Firm Mode] > Khách hàng > Cty TNHH Minh Phát    [Mở Bàn làm việc] [Tạm ngưng]
Tabs: [Thông tin pháp lý] [Cấu hình & Chế độ] [CSDL & Kết nối] [Nhật ký]
+----------------------------------------------------------------------------------+
| MST: 0312345678 | Tên: Cty TNHH Minh Phát | Địa chỉ: Phường Bến Nghé, TP.HCM     |
| Chế độ KT: TT 99/2025/TT-BTC | Năm tài chính: 01/01 - 31/12 | Trạng thái: ACTIVE |
| DB: acct_0312345678 | Migration: v0006 (Mới nhất) | Kết nối: OK (4ms)            |
+----------------------------------------------------------------------------------+
```

### `FIRM-ONB-001` — Tiếp nhận Khách hàng mới (Onboarding Wizard)
```text
[AppShell: Firm Mode] > Tiếp nhận Khách hàng mới
Stepper: (1) Pháp lý & MST -> (2) Chế độ KT -> (3) Cấp phát DB -> (4) Danh mục & Số dư -> (5) Kích hoạt
+----------------------------------------------------------------------------------+
| [Nội dung bước hiện tại: MST, Tên, Địa chỉ 2 cấp, Ngành (Trading/Const/Service)] |
|                                                [Quay lại] [Lưu & Tiếp tục]       |
+--------------------------------------------------+-------------------------------+
```

### `FIRM-OPS-001` — Sức khỏe CSDL & Sao lưu
```text
[AppShell: Firm Mode] > Sức khỏe CSDL & Sao lưu                [Kiểm tra toàn bộ]
| DB Name          | Kích thước | Kết nối | Backup gần nhất | Hành động          |
| accounting_ctrl  | 12 MB      | OK      | 18/12 02:00     | [Sao lưu ngay]     |
| acct_0312345678  | 48 MB      | OK      | 18/12 02:05     | [Sao lưu] [Khôi phục]|
```

### `FIRM-AUD-001` — Nhật ký Hệ thống Văn phòng
```text
[AppShell: Firm Mode] > Nhật ký Hệ thống
Filter: [Từ ngày - Đến ngày] [Người thực hiện] [Loại sự kiện] [Xuất CSV]
| Thời gian        | Người dùng | Hành động       | Đối tượng      | Chi tiết      |
```

### `FIRM-SET-001` — Cài đặt Văn phòng
```text
[AppShell: Firm Mode] > Cài đặt Văn phòng
| Tên đơn vị dịch vụ: [...] | Đường dẫn lưu trữ backup: [...] | [Lưu cài đặt]     |
```

---

## 4. Client Workspace & Setup (`ACC-DASH-*`, `ACC-SET-*`)

### `ACC-DASH-001` — Bàn làm việc Khách hàng
```text
[AppShell: Client Mode] > Bàn làm việc
+-------------------+-------------------+-------------------+-------------------+
| Tiền mặt & NH     | Phải thu (131)    | Phải trả (331)    | Tồn kho (156)     |
| 1.250.000.000 đ   | 420.000.000 đ     | 310.000.000 đ     | 890.000.000 đ     |
+-------------------+-------------------+-------------------+-------------------+
| Việc cần xử lý kỳ 12/2026:                                                       |
| [!] 3 Chứng từ Nháp chưa ghi sổ  [!] Kho-Sổ cái chưa tính giá BQGQ tháng 12      |
| Truy cập nhanh: [+ Lập Chứng từ] [+ Hóa đơn Mua] [+ Hóa đơn Bán] [+ Phiếu Kho]   |
+----------------------------------------------------------------------------------+
```

### `ACC-SET-001` — Thông tin Doanh nghiệp & Chế độ
```text
[AppShell] > Thiết lập > Thông tin Doanh nghiệp
| MST (Khóa): 0312345678 | Tên: [Cty TNHH Minh Phát] | Địa chỉ: [...]            |
| Chế độ KT: [TT 99/2025/TT-BTC v] | Phương pháp tính giá kho: [BQGQ cuối kỳ v]   |
| [x] Chặn xuất âm kho   [ ] Kích hoạt Xây lắp   [ ] Kích hoạt Dịch vụ   [Lưu]    |
```

### `ACC-SET-002` — Kỳ kế toán
```text
[AppShell] > Thiết lập > Kỳ kế toán                             [+ Tạo năm tài chính]
| Kỳ      | Từ ngày    | Đến ngày   | Trạng thái | Chứng từ nháp | Hành động       |
| 11/2026 | 01/11/2026 | 30/11/2026 | Đã khóa    | 0             | [Mở khóa]       |
| 12/2026 | 01/12/2026 | 31/12/2026 | Đang mở    | 3             | [Khóa sổ]       |
```

### `ACC-SET-003` — Hệ thống Tài khoản (Chart of Accounts)
```text
[AppShell] > Thiết lập > Hệ thống Tài khoản                         [+ Thêm TK con]
Filter: [Tìm số TK / Tên TK...] [Nhóm TK: Tất cả v]
| Số TK | Tên tài khoản          | Tính chất | Theo dõi chi tiết | Trạng thái |
| 111   | Tiền mặt               | Dư Nợ     | Tiền tệ           | Hoạt động  |
| 131   | Phải thu khách hàng    | Lưỡng tính| Đối tượng         | Hoạt động  |
```

### `ACC-SET-004` — Số dư Đầu kỳ
```text
[AppShell] > Thiết lập > Số dư Đầu kỳ          [Nhập Excel] [Lưu số dư] [Kiểm tra]
| Số TK | Tên tài khoản | Dư Nợ đầu kỳ | Dư Có đầu kỳ | Chi tiết đối tượng/kho     |
| Tổng  |               | 2.500.000.000| 2.500.000.000| [OK: Cân đối Nợ = Có]      |
```

### `ACC-SET-005` — Chính sách & Đánh số chứng từ
```text
[AppShell] > Thiết lập > Chính sách & Đánh số
| Loại chứng từ | Tiền tố | Độ dài số | Tự động tăng | Mẫu hiện tại | [Lưu]     |
| Phiếu thu     | PT-     | 5         | [x]          | PT-00012     |           |
```

---

## 5. Master Data (`ACC-MDM-*`)

### `ACC-MDM-001` — Khách hàng & Nhà cung cấp
```text
[AppShell] > Danh mục > Đối tượng (KH / NCC)               [+ Thêm mới] [Nhập Excel]
Tabs: [Tất cả] [Khách hàng] [Nhà cung cấp]   Filter: [Tìm MST / Mã / Tên...]
| Mã ĐT | MST        | Tên đối tượng        | Loại   | SĐT        | Công nợ | Sửa |
(Click [+ Thêm mới] hoặc dòng -> mở Drawer bên phải nhập chi tiết)
```

### `ACC-MDM-002` — Vật tư, Hàng hóa & Dịch vụ
```text
[AppShell] > Danh mục > Vật tư, Hàng hóa                   [+ Thêm mới] [Nhập Excel]
Filter: [Tìm mã / tên hàng...] [Nhóm: Tất cả v] [Loại: Hàng hóa / Dịch vụ]
| Mã hàng | Tên hàng hóa / Dịch vụ | ĐVT | TK Kho | TK Doanh thu | Thuế suất | Sửa |
```

### `ACC-MDM-003` — Kho hàng & Đơn vị tính
```text
[AppShell] > Danh mục > Kho hàng & ĐVT                              [+ Thêm mới]
Tabs: [Kho hàng] [Đơn vị tính]
| Mã kho | Tên kho | Địa chỉ | Trạng thái | Hành động |
```

### `ACC-MDM-004` — Tài khoản Ngân hàng & Nhân viên
```text
[AppShell] > Danh mục > Ngân hàng & Nhân viên                       [+ Thêm mới]
Tabs: [Tài khoản Ngân hàng] [Nhân viên]
| Số TK NH | Tên ngân hàng | Chi nhánh | TK Kế toán (1121) | Trạng thái |
```

---

## 6. General Ledger & Vouchers (`ACC-GL-*`)

### `ACC-GL-001` — Danh sách Chứng từ
```text
[AppShell] > Kế toán Tổng hợp > Chứng từ                          [+ Lập Chứng từ]
Filter: [Từ-Đến ngày] [Loại CT] [Trạng thái: Nháp/Đã ghi sổ/Đã đảo] [Tìm số CT...]
| Ngày CT | Số CT    | Diễn giải          | Tổng tiền   | Trạng thái | Hành động  |
| 15/12   | PKT-0012 | Khấu hao TSCĐ T12  | 12.500.000  | Đã ghi sổ  | [Xem][Đảo] |
```

### `ACC-GL-002` — Lập / Sửa Chứng từ
```text
[AppShell] > Chứng từ > Lập Chứng từ     [Lưu nháp (Ctrl+S)] [Ghi sổ (Ctrl+Enter)]
Header: Số CT: [PKT-0013] | Ngày CT: [18/12/2026] | Ngày HT: [18/12/2026]
        Diễn giải: [............................................................]
Grid:
| # | Diễn giải dòng | TK Nợ | TK Có | Số tiền (VND) | Đối tượng | Kho/CP | [x] |
| 1 | ...            | 6421  | 1111  | 2.000.000     | ...       | ...    |     |
Footer: Tổng Nợ: 2.000.000 | Tổng Có: 2.000.000 | [OK: Cân đối] | [Đính kèm CT gốc]
```

### `ACC-GL-003` — Chi tiết & Ghi sổ Chứng từ
```text
[AppShell] > Chứng từ > PKT-0012  [Badge: Đã ghi sổ]   [In] [Ghi đảo] [Lịch sử]
(Read-only header + lines + tab [Chứng từ gốc đính kèm] + tab [Nhật ký ghi sổ])
```

### `ACC-GL-004` — Sổ cái & Nhật ký chung
```text
[AppShell] > Kế toán Tổng hợp > Sổ cái & Nhật ký chung
Filter: [Loại sổ: Sổ cái / Nhật ký chung] [Tài khoản: 1111 v] [Kỳ: 12/2026] [Xem] [Xuất Excel]
| Ngày HT | Số CT | Diễn giải | TK Đối ứng | Phát sinh Nợ | Phát sinh Có | Số dư |
```

### `ACC-GL-005` — Bảng cân đối tài khoản (Trial Balance)
```text
[AppShell] > Kế toán Tổng hợp > Bảng cân đối tài khoản   [Kỳ: 12/2026] [Xem] [Xuất]
| Số TK | Tên TK | Dư đầu kỳ (Nợ/Có) | Phát sinh (Nợ/Có) | Dư cuối kỳ (Nợ/Có) |
```

### `ACC-GL-006` — Khóa sổ & Kết chuyển cuối kỳ
```text
[AppShell] > Kế toán Tổng hợp > Khóa sổ cuối kỳ
Checklist: [✓] Không còn CT Nháp  [✓] Đã tính giá kho  [✓] CĐTK cân đối
1. [Chạy bút toán kết chuyển 511/632/642 -> 911 -> 421]
2. [Khóa sổ Kỳ 12/2026]
```

---

## 7. Cash & Bank (`ACC-CASH-*`)

### `ACC-CASH-001` — Thu / Chi Tiền mặt & Ngân hàng
```text
[AppShell] > Tiền mặt & Ngân hàng > Danh sách    [+ Phiếu Thu] [+ Phiếu Chi] [+ Báo Có] [+ Báo Nợ]
| Ngày | Số CT | Loại | Đối tượng | Số tiền | TK NH/Quỹ | Trạng thái | Hành động |
```

### `ACC-CASH-002` — Phiếu Thu / Chi / Báo Có / Báo Nợ
```text
(Tái sử dụng bố cục ACC-GL-002 + chọn Quỹ/TK Ngân hàng + đối tượng thu/chi)
```

### `ACC-CASH-003` — Sổ quỹ Tiền mặt & Sổ Tiền gửi
```text
[AppShell] > Tiền mặt & Ngân hàng > Sổ quỹ / Sổ Tiền gửi   [Chọn Quỹ/TK NH] [Kỳ] [Xuất]
```

### `ACC-CASH-004` — Đối chiếu Ngân hàng
```text
[AppShell] > Tiền mặt & Ngân hàng > Đối chiếu Ngân hàng   [Nhập sao kê CSV] [Tự động khớp]
Left: Sao kê Ngân hàng | Right: Sổ Tiền gửi (1121) | Status: Đã khớp / Chênh lệch
```

---

## 8. Purchasing & Sales (`ACC-PUR-*`, `ACC-SAL-*`)

### `ACC-PUR-001` / `ACC-SAL-001` — Danh sách Hóa đơn Mua / Bán
```text
[AppShell] > Mua hàng / Bán hàng > Hóa đơn           [+ Lập Hóa đơn]
Filter: [Từ-Đến ngày] [NCC/KH] [Trạng thái thanh toán] [Trạng thái ghi sổ]
| Ngày HĐ | Số HĐ | Ký hiệu | Đối tượng | Tiền hàng | Thuế GTGT | Tổng TT | Trạng thái |
```

### `ACC-PUR-002` / `ACC-SAL-002` — Lập Hóa đơn Mua / Bán
```text
[AppShell] > Lập Hóa đơn Mua/Bán   [Lưu nháp] [Ghi sổ] [x] Tự động lập Phiếu Nhập/Xuất kho
Header: Đối tượng (NCC/KH), MST, Số HĐ, Ký hiệu, Ngày HĐ, HTTT (TM/CK/Công nợ)
Lines:  | Mã hàng | Tên hàng | Kho | ĐVT | SL | Đơn giá | Thành tiền | %GTGT | Tiền thuế |
Footer: Cộng tiền hàng | Tiền thuế GTGT | Tổng thanh toán | [Tab: Đính kèm HĐĐT]
```

### `ACC-PUR-003` / `ACC-SAL-003` — Trả lại hàng mua / Hàng bán bị trả lại
```text
(Form tương tự ACC-PUR-002/SAL-002, liên kết Hóa đơn gốc để điền sẵn dòng hàng trả lại)
```

---

## 9. Receivables & Payables (`ACC-ARAP-*`)

### `ACC-ARAP-001` — Tổng hợp & Tuổi nợ Phải thu / Phải trả
```text
[AppShell] > Công nợ > Tổng hợp & Tuổi nợ   Tabs: [Phải thu 131] [Phải trả 331] [Xuất]
| Mã ĐT | Tên ĐT | Dư đầu kỳ | Phát sinh tăng | Đã thanh toán | Dư cuối | Quá hạn >30n |
```

### `ACC-ARAP-002` — Đối chiếu & Sổ chi tiết Công nợ
```text
[AppShell] > Công nợ > Sổ chi tiết & Đối chiếu   [Chọn Đối tượng] [Kỳ] [In Biên bản đối chiếu]
```

---

## 10. Inventory (`ACC-INV-*`)

### `ACC-INV-001` — Danh sách Nhập / Xuất / Chuyển kho
```text
[AppShell] > Kho > Nhập / Xuất / Chuyển kho   [+ Phiếu Nhập] [+ Phiếu Xuất] [+ Chuyển kho]
```

### `ACC-INV-002` — Phiếu Nhập / Xuất / Chuyển kho
```text
Header: Loại phiếu, Kho xuất/nhập, Ngày, Diễn giải
Lines:  | Mã hàng | Tên hàng | ĐVT | Tồn hiện tại | SL | Đơn giá | Thành tiền | TK Nợ/Có |
(Cảnh báo đỏ nếu SL > Tồn hiện tại khi chặn xuất âm kho)
```

### `ACC-INV-003` — Kiểm kê & Điều chỉnh Kho
```text
[AppShell] > Kho > Kiểm kê kho   [Chọn Kho] [Ngày kiểm kê] [Lấy số liệu sổ sách] [Lập phiếu điều chỉnh]
| Mã hàng | Tên hàng | Tồn sổ sách | Tồn thực tế | Chênh lệch | Giá trị chênh lệch |
```

### `ACC-INV-004` — Tính giá Bình quân & Đối chiếu Kho - Sổ cái
```text
[AppShell] > Kho > Tính giá & Đối chiếu   [Kỳ: 12/2026] [Chạy tính giá BQGQ] [Đối chiếu 156]
Panel 1: Kết quả tính giá BQGQ theo mặt hàng / kho
Panel 2: So sánh Tổng giá trị Tồn kho vs Dư Nợ TK 152/156 trên Sổ cái (Cảnh báo nếu lệch)
```

### `ACC-INV-005` — Thẻ kho & Tổng hợp Tồn kho
```text
[AppShell] > Kho > Thẻ kho & Tồn kho   [Chọn Kho] [Chọn Hàng] [Kỳ] [Xem] [Xuất Excel]
```

---

## 11. Tax & Financial Statements (`ACC-TAX-*`, `ACC-REP-*`)

### `ACC-TAX-001` — Bảng kê & Tờ khai Thuế GTGT
```text
[AppShell] > Thuế > Thuế GTGT   Tabs: [Bảng kê Mua vào] [Bảng kê Bán ra] [Tờ khai 01/GTGT]
Filter: [Kỳ: Tháng/Quý] [Kiểm tra chéo 133/3331] [Xuất Excel/XML]
```

### `ACC-REP-001` — Báo cáo Tài chính (TT99 / TT133)
```text
[AppShell] > Báo cáo Tài chính   [Chế độ: TT99/2025] [Kỳ: Năm 2026] [Lập báo cáo] [Xuất PDF/Excel]
Tabs: [Báo cáo Tình hình TC] [KQ Hoạt động KD] [Lưu chuyển tiền tệ] [Thuyết minh]
Banner: [✓] Kiểm tra chéo: Tổng Tài sản == Tổng Nguồn vốn
```

---

## 12. Documents, Audit & Industry Extensions (`ACC-DOC-*`, `ACC-AUD-*`, `ACC-CON-*`, `ACC-SVC-*`)

### `ACC-DOC-001` — Kho Tài liệu & Chứng từ gốc
```text
[AppShell] > Tài liệu > Kho chứng từ   [Tải lên]   Filter: [Loại] [Đã gắn CT / Chưa gắn]
| Tên tệp | Loại | Ngày tải | Chứng từ liên kết | Hành động [Xem] [Gắn vào CT] |
```

### `ACC-AUD-001` — Nhật ký Thao tác Khách hàng
```text
[AppShell] > Nhật ký Thao tác   Filter: [Từ-Đến ngày] [Người dùng] [Loại chứng từ]
```

### `ACC-CON-001` — Công trình & Hợp đồng Xây lắp (P2 — Chỉ hiện khi bật Xây lắp)
```text
[AppShell] > Xây lắp > Công trình & Hợp đồng   [+ Thêm công trình]
| Mã CT | Tên công trình | Chủ đầu tư | Giá trị HĐ | Chi phí 154 | Doanh thu | Trạng thái |
```

### `ACC-SVC-001` — Hợp đồng & Doanh thu Dịch vụ (P2 — Chỉ hiện khi bật Dịch vụ)
```text
[AppShell] > Dịch vụ > Hợp đồng Dịch vụ   [+ Thêm hợp đồng]
| Mã HĐ | Khách hàng | Nội dung dịch vụ | Giá trị | Đã ghi nhận | Còn lại | Trạng thái |
```
