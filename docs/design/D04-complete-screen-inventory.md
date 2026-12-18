# D04 — Complete Screen Inventory

**Total Screens:** 47 (2 Existing, 45 Proposed/Missing)  
**Priority Breakdown:** P0 = 24, P1 = 15, P2 = 8

| Screen ID | Vietnamese Name | English Name | Plane | Module | Type | Priority | Status | Reference |
|---|---|---|---|---|---|---|---|---|
| **Authentication & Entry** | | | | | | | | |
| `AUTH-001` | Đăng nhập | Login | Firm/Entry | Auth | Form | P0 | Existing | Original |
| `AUTH-002` | Hồ sơ & Đổi mật khẩu | Profile & Password | Firm/Entry | Auth | Form | P1 | Missing | Original |
| **Firm Control Plane** | | | | | | | | |
| `FIRM-DASH-001` | Tổng quan Văn phòng | Firm Dashboard | Firm | Firm Control | Dashboard | P0 | Missing | FAO.BK |
| `FIRM-CLI-001` | Danh sách Khách hàng | Client List | Firm | Clients | List | P0 | Missing | FAO.BK |
| `FIRM-CLI-002` | Chi tiết Khách hàng | Client Detail | Firm | Clients | Detail | P0 | Missing | FAO.BK |
| `FIRM-ONB-001` | Tiếp nhận Khách hàng mới | Client Onboarding | Firm | Onboarding | Wizard | P0 | Missing | FAO.BK |
| `FIRM-OPS-001` | Sức khỏe CSDL & Sao lưu | DB Health & Backup | Firm | Operations | Dashboard | P1 | Missing | Original |
| `FIRM-AUD-001` | Nhật ký Hệ thống Văn phòng | Firm Audit Log | Firm | Audit | List | P1 | Missing | Original |
| `FIRM-SET-001` | Cài đặt Văn phòng | Firm Settings | Firm | Settings | Form | P2 | Missing | Original |
| **Client Workspace & Setup** | | | | | | | | |
| `ACC-DASH-001` | Bàn làm việc Khách hàng | Client Workspace | Client | Workspace | Dashboard | P0 | Existing (Shell) | MISA/FAO |
| `ACC-SET-001` | Thông tin Doanh nghiệp & Chế độ | Company & Regime Setup | Client | Setup | Form | P0 | Missing | MISA/FAO |
| `ACC-SET-002` | Kỳ kế toán | Accounting Periods | Client | Setup | List/Action | P0 | Missing | MISA |
| `ACC-SET-003` | Hệ thống Tài khoản | Chart of Accounts | Client | Setup | List/Form | P0 | Missing | MISA/FAO |
| `ACC-SET-004` | Số dư Đầu kỳ | Opening Balances | Client | Setup | Form/Grid | P0 | Missing | MISA/FAO |
| `ACC-SET-005` | Chính sách & Đánh số chứng từ | Policies & Numbering | Client | Setup | Form | P1 | Missing | MISA |
| **Master Data (Danh mục)** | | | | | | | | |
| `ACC-MDM-001` | Khách hàng & Nhà cung cấp | Customers & Suppliers | Client | Master Data | List/Drawer | P0 | Missing | MISA/FAO |
| `ACC-MDM-002` | Vật tư, Hàng hóa & Dịch vụ | Items & Services | Client | Master Data | List/Drawer | P0 | Missing | MISA/FAO |
| `ACC-MDM-003` | Kho hàng & Đơn vị tính | Warehouses & UOMs | Client | Master Data | List/Drawer | P0 | Missing | MISA |
| `ACC-MDM-004` | Tài khoản Ngân hàng & Nhân viên | Bank Accounts & Employees | Client | Master Data | List/Drawer | P1 | Missing | MISA |
| **General Ledger & Vouchers** | | | | | | | | |
| `ACC-GL-001` | Danh sách Chứng từ | Voucher List | Client | GL | List | P0 | Missing | MISA/FAO |
| `ACC-GL-002` | Lập / Sửa Chứng từ | Voucher Entry | Client | GL | Form | P0 | Missing | MISA/FAO |
| `ACC-GL-003` | Chi tiết & Ghi sổ Chứng từ | Voucher Detail & Post | Client | GL | Detail | P0 | Missing | MISA/FAO |
| `ACC-GL-004` | Sổ cái & Nhật ký chung | General Ledger & Journal | Client | GL | Report | P0 | Missing | MISA/FAO |
| `ACC-GL-005` | Bảng cân đối tài khoản | Trial Balance | Client | GL | Report | P0 | Missing | MISA/FAO |
| `ACC-GL-006` | Khóa sổ & Kết chuyển cuối kỳ | Period Close & Closing | Client | GL | Wizard | P0 | Missing | MISA/FAO |
| **Cash & Bank** | | | | | | | | |
| `ACC-CASH-001` | Thu / Chi Tiền mặt & Ngân hàng | Cash & Bank Transactions | Client | Treasury | List | P0 | Missing | MISA |
| `ACC-CASH-002` | Phiếu Thu / Chi / Báo Có / Báo Nợ | Cash/Bank Voucher Form | Client | Treasury | Form | P0 | Missing | MISA |
| `ACC-CASH-003` | Sổ quỹ Tiền mặt & Sổ Tiền gửi | Cash & Bank Books | Client | Treasury | Report | P1 | Missing | MISA |
| `ACC-CASH-004` | Đối chiếu Ngân hàng | Bank Reconciliation | Client | Treasury | Workspace | P1 | Missing | MISA |
| **Purchasing & Sales** | | | | | | | | |
| `ACC-PUR-001` | Danh sách Hóa đơn Mua hàng | Purchase Invoices | Client | Purchasing | List | P0 | Missing | MISA |
| `ACC-PUR-002` | Lập Hóa đơn Mua hàng | Purchase Invoice Form | Client | Purchasing | Form | P0 | Missing | MISA |
| `ACC-PUR-003` | Trả lại hàng mua | Purchase Return | Client | Purchasing | Form | P1 | Missing | MISA |
| `ACC-SAL-001` | Danh sách Hóa đơn Bán hàng | Sales Invoices | Client | Sales | List | P0 | Missing | MISA |
| `ACC-SAL-002` | Lập Hóa đơn Bán hàng | Sales Invoice Form | Client | Sales | Form | P0 | Missing | MISA |
| `ACC-SAL-003` | Hàng bán bị trả lại | Sales Return | Client | Sales | Form | P1 | Missing | MISA |
| **Receivables & Payables** | | | | | | | | |
| `ACC-ARAP-001` | Tổng hợp & Tuổi nợ Phải thu/Phải trả | AR/AP Aging & Summary | Client | AR/AP | Report | P0 | Missing | MISA/FAO |
| `ACC-ARAP-002` | Đối chiếu & Sổ chi tiết Công nợ | Debt Reconciliation & Statement | Client | AR/AP | Report | P1 | Missing | MISA |
| **Inventory (Trading)** | | | | | | | | |
| `ACC-INV-001` | Danh sách Nhập / Xuất / Chuyển kho | Inventory Movements | Client | Inventory | List | P0 | Missing | MISA |
| `ACC-INV-002` | Phiếu Nhập / Xuất / Chuyển kho | Inventory Voucher Form | Client | Inventory | Form | P0 | Missing | MISA |
| `ACC-INV-003` | Kiểm kê & Điều chỉnh Kho | Stock Count & Adjustment | Client | Inventory | Form | P1 | Missing | MISA |
| `ACC-INV-004` | Tính giá Bình quân & Đối chiếu Kho-Sổ cái | Weighted-Avg & GL Recon | Client | Inventory | Workspace | P0 | Missing | MISA |
| `ACC-INV-005` | Thẻ kho & Tổng hợp Tồn kho | Inventory Card & Balance | Client | Inventory | Report | P1 | Missing | MISA |
| **Tax & Financial Statements** | | | | | | | | |
| `ACC-TAX-001` | Bảng kê & Tờ khai Thuế GTGT | VAT Lists & Declaration | Client | Tax | Report/Form | P0 | Missing | MISA/FAO |
| `ACC-REP-001` | Báo cáo Tài chính (TT99/TT133) | Financial Statements | Client | Reporting | Report | P0 | Missing | MISA/FAO |
| **Documents & Audit** | | | | | | | | |
| `ACC-DOC-001` | Kho Tài liệu & Chứng từ gốc | Document Repository | Client | Documents | List/Drawer | P1 | Missing | MISA |
| `ACC-AUD-001` | Nhật ký Thao tác Khách hàng | Client Audit Trail | Client | Audit | List | P1 | Missing | Original |
| **Industry Extensions (Hidden by Default)** | | | | | | | | |
| `ACC-CON-001` | Công trình & Hợp đồng Xây lắp | Construction Projects | Client | Construction | List/Detail | P2 | Missing | MISA |
| `ACC-SVC-001` | Hợp đồng & Doanh thu Dịch vụ | Service Contracts | Client | Services | List/Detail | P2 | Missing | Original |
