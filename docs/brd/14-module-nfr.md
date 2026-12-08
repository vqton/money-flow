# Module NFR — Non-Functional Requirements (Yêu cầu Phi chức năng)

---

## 1. Objective & Scope

- **Objective:** Đảm bảo **Money Flow** đáp ứng đầy đủ các tiêu chuẩn kỹ thuật – vận hành – bảo mật – pháp lý cho phần mềm kế toán triển khai *on-premise* (internet hạn chế, không *public exposure* thường trực), tuân thủ **Điều 28 Thông tư 99/2025/TT-BTC**, **Luật Bảo vệ dữ liệu cá nhân 91/2025/QH15** & **NĐ 356/2025/NĐ-CP**, **Luật An ninh mạng 116/2025/QH15**, và **Luật Giao dịch điện tử 20/2023/QH15**.

---

## 2. Circular 99/2025/TT-BTC — Article 28 Compliance (Verified)

| Tiêu chuẩn (Art. 28) | Yêu cầu nghiệp vụ (Business Requirement) | ID |
|---|---|---|
| **1. Legal Conformity (Tuân thủ pháp luật)** | Phần mềm **MUST** đảm bảo nguyên tắc kế toán, biểu mẫu, sổ sách, BCTC đúng quy định hiện hành (TT 99/2025 & TT 133/2016) và cho phép cấu hình *date-effective*. | `BR-NFR-001` |
| **2. Accuracy & No Duplication (Chính xác, không trùng lặp)** | Mọi tính toán tiền tệ **MUST** dùng `Decimal` (cấm `float`); không cho phép ghi nhận trùng số chứng từ/hóa đơn cùng kỳ/cùng MST; đảm bảo `Debit = Credit > 0`. | `BR-NFR-002` |
| **3. Chronological Change Trail (Dấu vết sửa đổi theo thời gian)** | Mọi thao tác tạo, *Post*, *Void*, *Close/Reopen* **MUST** lưu vết theo thứ tự thời gian thực (UTC + local timestamp), không cho phép chèn lùi thời gian *audit log*. | `BR-NFR-003` |
| **4. Tamper Warning or Blocking (Cảnh báo / Chặn sửa xóa trái phép)** | Hệ thống **MUST** chặn tuyệt đối xóa vật lý chứng từ đã *Post* và cảnh báo/chặn nếu phát hiện thay đổi dữ liệu ngoài luồng phần mềm (*tamper detection*). | `BR-NFR-004` |
| **5. Timely Data Output (Kết xuất dữ liệu kịp thời)** | Kết xuất Sổ cái, BCTC, Tờ khai thuế (XML/PDF/Excel) **MUST** hoàn thành nhanh chóng phục vụ kiểm toán/thanh tra thuế theo yêu cầu. | `BR-NFR-005` |
| **6. Connectivity (Khả năng kết nối)** | Hỗ trợ kết nối *on-demand* (HĐĐT, ngân hàng qua file) và hoạt động *offline-first* khi internet hạn chế. | `BR-NFR-006` |
| **7. Upgradability (Khả năng nâng cấp)** | Hỗ trợ cập nhật quy định pháp luật, biểu mẫu, thuế suất mới mà không làm sai lệch dữ liệu lịch sử. | `BR-NFR-007` |

> **Related BRs (`BR-NFR-001..007` ↔ `BR-COMP-002`):** `BR-COMP-002` (`01-legal-matrix.md`) summarizes Circular 99/2025 compliance; **authoritative for implementation & tests: `BR-NFR-001..007`** (except immutable append-only `audit_logs`, where `BR-NFR-003`/`004` defer to **`BR-NFR-009`**).

---

## 3. Security, Access Control & Data Protection

- **Roles & Least Privilege (`BR-NFR-008`):** Phân quyền theo vai trò (*RBAC*) kết hợp danh sách `company_id` được giao; nhân viên chỉ thấy đúng ~10 *clients* phụ trách; *System Admin* không được xem dữ liệu lương/CCCD chi tiết hoặc hạch toán.
  - *Related BRs:* ↔ `BR-PRAC-001`, `BR-PRAC-002`, `BR-COMP-002`. **Authoritative for implementation & tests: `BR-PRAC-001`** (tenant `company_id` isolation, `POC-03`) & **`BR-PRAC-002`** (`Maker != Checker`, [ADR-0006](../adr/0006-sod-approval-threshold.md)); `BR-NFR-008` covers RBAC & System Admin PII restriction.
- **Immutable Audit Log (`BR-NFR-009`):** Nhật ký kiểm toán chỉ được phép ghi thêm (*append-only*), cấm sửa/xóa kể cả bởi *System Admin*.
  - *Related BRs:* ↔ `BR-NFR-003`, `BR-NFR-004`, `BR-COMP-002`. **Authoritative for implementation & tests: `BR-NFR-009`** (`audit_logs` append-only invariant).
- **E-Signature (`BR-NFR-010` — `Luật GDĐT 20/2023/QH15 Đ13, 21.2, 22–23`):** Hỗ trợ lưu metadata chữ ký số, chứng thư số, mã băm (*hash*) tài liệu đính kèm; khóa sửa chứng từ sau khi đã ký số; hệ thống lưu trữ, xử lý chứng thư điện tử đáp ứng an toàn thông tin mạng **tối thiểu cấp độ 3** (`Đ21.2`).
- **Personal Data Duties, Cybersecurity & Encryption (`BR-NFR-011` — `Luật 91/2025`, `NĐ 356/2025 Đ5, Đ13`, `Luật 116/2025 Đ8, Đ25`):**
  - Mã hóa dữ liệu nhạy cảm (CCCD, tài khoản ngân hàng, lương) *at rest* và *in transit*.
  - Theo dõi **SLA quyền chủ thể dữ liệu** (`NĐ 356/2025 Đ5`): phản hồi trong **02 ngày làm việc**, xử lý trong **15 ngày**; lưu hồ sơ chỉ định **nhân sự/bộ phận BVPDL (DPO)** bằng văn bản (`Đ13`).
  - Hỗ trợ phân loại hệ thống thông tin theo **5 cấp độ** (`Luật 116/2025 Đ8`) và truy xuất nhật ký cung cấp thông tin trong **24 giờ** khi có yêu cầu của cơ quan chuyên trách (`Đ25`).

---

## 4. Availability, Backup, Retention & Offline Updates

- **Backup & Tested Restore (`BR-NFR-012`):**
  - **RPO (Recovery Point Objective):** Tối đa **24 giờ** (sao lưu tự động hàng ngày + sao lưu trước khi *Close Period* hoặc nâng cấp).
  - **RTO (Recovery Time Objective):** Tối đa **4 giờ** để khôi phục hoàn toàn hệ thống *on-premise*.
  - Bắt buộc có tính năng **kiểm thử khôi phục (*Restore Drill*)** định kỳ và ghi nhận biên bản kiểm thử.
- **Retention & Legal Destruction (`BR-NFR-013` — `Luật Kế toán 88/2015 Đ41.5`, `NĐ 174/2016`):** Lưu trữ chứng từ, sổ sách, BCTC tối thiểu theo thời hạn luật định (**05 năm**, **10 năm**, **vĩnh viễn**; đưa vào lưu trữ trong 12 tháng kể từ ngày kết thúc kỳ kế toán năm). Chỉ cho phép tiêu hủy/xóa dữ liệu hết hạn lưu trữ khi có quyết định phê duyệt của *Firm Owner* và *Client Director* kèm *Audit Log*.
- **Offline Update Packages (`BR-NFR-014`):** Do triển khai *on-premise* hạn chế internet, hệ thống **MUST** hỗ trợ **gói cập nhật ngoại tuyến (*Offline Update Package*)** có chữ ký số xác thực để cập nhật thuế suất, ngưỡng, biểu mẫu mới bằng USB/file nội bộ.

---

## 5. Performance, Concurrency & Usability

- **Performance & Volumes (`BR-NFR-015`):** Đáp ứng mượt mà cho công ty dịch vụ kế toán quản lý **50–200 *client companies*** trên một máy chủ *on-premise*; mỗi *client* có thể đạt **100,000+ dòng bút toán/năm**. Thời gian lập *Trial Balance* / BCTC 1 năm cho 1 *client* `< 5 giây`.
- **Concurrency (`BR-NFR-016`):** Thiết kế và nghiệm thu cho **20 nhân viên làm việc đồng thời** trên mạng LAN nội bộ mà không xung đột khóa sổ hay sai lệch số dư (khớp [ADR-0009](../adr/0009-hybrid-architecture.md)). `POC-02` đo thêm mức **50 nhân viên** làm chỉ số dự phòng (*headroom*, mang tính tham khảo — **không** phải cổng pass/fail trừ khi Vincent đặt ngưỡng riêng).
- **Usability (`BR-NFR-017`):** Giao diện tối ưu cho kế toán viên xử lý ~10 *clients* (chuyển nhanh giữa các *clients* có nhãn màu/tên công ty rõ ràng để chống hạch toán nhầm; phím tắt nhập liệu nhanh tương đương MISA/Fast/Bravo).

---

## 6. Localization, Formatting & Rounding Rules

- **Vietnamese Unicode (`BR-NFR-018`):** Hỗ trợ đầy đủ bảng mã **UTF-8 (Unicode dựng sẵn)** cho tiếng Việt có dấu trên toàn bộ giao diện, tìm kiếm, báo cáo PDF/Excel/XML.
- **Number & Date Formats (`BR-NFR-019`):** Hiển thị ngày theo chuẩn Việt Nam `DD/MM/YYYY` (lưu trữ chuẩn ISO `YYYY-MM-DD`); phân cách hàng nghìn và thập phân cấu hình theo chuẩn kế toán VN (ví dụ `1.000.000,00` hoặc `1,000,000.00`).
- **VND Rounding Rules (`BR-NFR-020`):** Đồng VND làm tròn đến **0 chữ số thập phân** (đồng Việt Nam) theo quy tắc làm tròn chuẩn (*Half-up*); ngoại tệ giữ tối thiểu 2–4 chữ số thập phân tùy loại tiền.

---

## 7. Licensing & Support

- **Licensing (`BR-NFR-021`):** Cấp phép *on-premise* theo gói số lượng *client companies* hoặc số *concurrent users*, kích hoạt ngoại tuyến (*offline license key*) không yêu cầu kết nối internet thường trực.
- **Support (`BR-NFR-022`):** Hỗ trợ xuất gói chẩn đoán lỗi (*Diagnostic Bundle* đã ẩn/che dữ liệu nhạy cảm của khách hàng) để đội kỹ thuật xử lý sự cố từ xa khi không có *public exposure*.

---

## 8. Acceptance Criteria (Selected Key NFRs)

- **BR-NFR-009 (Audit Log):** **Given** bất kỳ người dùng nào (kể cả *System Admin*), **When** cố gắng sửa hoặc xóa một dòng trong *Audit Log*, **Then** hệ thống chặn tuyệt đối (`OPERATION_NOT_PERMITTED`).
- **BR-NFR-014 (Offline Update):** **Given** máy chủ *on-premise* ngắt internet hoàn toàn, **When** *System Admin* nạp *Offline Update Package* chứa biểu mẫu thuế mới, **Then** hệ thống xác thực chữ ký gói tin và cập nhật thành công biểu mẫu *date-effective* mới.

---

## 9. Open Questions & Verified Baseline

- **Đã xác minh (`2026-12-07`):** **TT 99/2025/TT-BTC Điều 28.1.a–e & 28.2**; **Luật Kế toán 88/2015 Điều 41.3 & 41.5** & **NĐ 174/2016**; **Luật GDĐT 20/2023 Điều 13, 21.2, 22–23**; **NĐ 356/2025 Điều 5, 13**; **Luật ANM 116/2025 Điều 8, 25, 44**.
- **Open Question:** Công ty dịch vụ kế toán có yêu cầu **RPO/RTO** khắt khe hơn (ví dụ RPO $\le 1$ giờ) đối với dữ liệu đang nhập liệu trong ngày không?
