# Module PRACTICE — Accounting Firm Practice Management (Quản trị Công ty Dịch vụ Kế toán)

---

## 1. Objective, Scope, Out of Scope

- **Objective:** Quản lý vận hành nội bộ của công ty dịch vụ kế toán (*accounting service firm*): tiếp nhận & bàn giao khách hàng, kiểm soát hợp đồng/phí dịch vụ, thu thập chứng từ từ email/chat, điều phối lịch hạn nộp trên toàn bộ *clients* (~10 *clients*/nhân viên), quy trình *Maker-Checker*, cô lập dữ liệu tuyệt đối, bàn giao khi nhân sự nghỉ việc, xuất dữ liệu khi thanh lý hợp đồng và tuân thủ nghĩa vụ KYC/AML.
- **In Scope:**
  - *Client Onboarding & Handover* (hồ sơ pháp lý, số dư đầu kỳ, kiểm tra dữ liệu cũ).
  - *Engagement Scope & Fees* (phạm vi dịch vụ: Thuế/BCTC/Lương, phí định kỳ & phát sinh).
  - *Document Collection* từ file email/chat (kéo thả, gắn nhãn, chuyển vào hàng đợi hạch toán).
  - *Per-client Deadline Calendar* (lịch hạn nộp VAT/CIT/PIT/BCTC trên tất cả *clients*).
  - *Work Queue*, *Maker-Checker Review*, *Client Approval* (xác nhận của Giám đốc khách hàng).
  - *Strict Client Data Isolation* (cô lập tuyệt đối theo `company_id`).
  - *Staff Offboarding* (thu hồi quyền tức thì & chuyển giao ~10 *clients* cho nhân sự mới).
  - *Exit Export* toàn bộ sổ sách & chứng từ khi khách hàng rời đi.
  - *AML Checks & Record Keeping* cho đơn vị cung cấp dịch vụ kế toán `[VERIFY: Luật Phòng, chống rửa tiền hiện hành]`.
- **Out of Scope:**
  - Kế toán nội bộ của chính công ty dịch vụ kế toán (được quản lý như một *tenant* riêng trong GL/AP/AR nếu cần).
  - Cổng chat/email tích hợp thời gian thực ngoài mạng nội bộ (chỉ hỗ trợ *upload/import* file thu thập được từ email/chat).

---

## 2. Actors, Permissions, Segregation of Duties

| Actor | Quyền chính trên Module PRACTICE | Hạn chế / SoD |
|---|---|---|
| **Firm Owner** | Phê duyệt *Onboarding*, *Engagement Scope & Fees*, *AML Review*, *Staff Offboarding*, *Exit Export*. | Không tự ý xóa *Audit Log* hoặc *KYC records*. |
| **Chief Accountant** | Điều phối *Work Queue*, thực hiện *Checker* (soát xét công việc của *Maker*), duyệt phát hành báo cáo cho *Client Director*. | Không tự *Maker* và tự *Checker* trên cùng một bộ hồ sơ trọng yếu. |
| **Client-facing Accountant** | *Maker* xử lý chứng từ thu thập từ email/chat, cập nhật tiến độ *Deadline Calendar* cho ~10 *clients* được giao. | Chỉ thấy đúng *clients* được phân công; không thấy *clients* của đồng nghiệp khác. |
| **Junior Data Entry** | Phân loại file chứng từ từ email/chat vào *Work Queue* (*Draft*). | **Cấm** duyệt *Checker*, xuất *Exit Export* hoặc xem hồ sơ *AML* nhạy cảm. |
| **Client Director** | Nhận thông báo nghĩa vụ thuế, phê duyệt/xác nhận hồ sơ (*Client Approval*). | Chỉ xem/duyệt hồ sơ của chính công ty mình. |
| **System Admin** | Cấp/thu hồi quyền truy cập theo danh sách *clients*, thực hiện *Staff Offboarding* kỹ thuật. | **Cấm** xem nội dung chứng từ kế toán/KYC chi tiết. |

---

## 3. Process Flow (Mermaid)

```mermaid
flowchart LR
  subgraph Onboarding["Onboarding & AML"]
    O1["Tiếp nhận Client & KYC / AML Check"] --> O2["Thiết lập Scope, Fees & Deadline Calendar"]
    O2 --> O3["Phân công Accountant (~10 clients)"]
  end
  subgraph Daily["Daily Work Queue & Maker-Checker"]
    D1["Thu thập file từ Email/Chat vào Work Queue"] --> D2["Maker (Accountant) hạch toán & lập tờ khai"]
    D2 --> D3["Checker (Chief Accountant) soát xét"]
    D3 --> D4["Client Director xác nhận (Client Approval)"]
  end
  subgraph Exit["Offboarding & Exit Export"]
    E1["Nhân viên nghỉ việc -> Thu hồi quyền & Chuyển giao Clients"]
    E2["Client chấm dứt HĐ -> Xuất Exit Export (Full Books + Attachments)"]
  end
  O3 --> D1
  D4 --> E1
  D4 --> E2
```

---

## 4. Master Data & Field List

| Entity | Field | Meaning | Mandatory | Validation | Legal Source |
|---|---|---|---|---|---|
| **Client Engagement** | `company_id`, `scope_tags`, `monthly_fee`, `start_date`, `end_date`, `assigned_staff_id` | Hợp đồng dịch vụ, phạm vi, phí, nhân sự phụ trách | Yes | `monthly_fee >= 0`; 1 nhân sự gán đúng tập *clients* | Luật KT 88/2015 `[VERIFY]` |
| **AML / KYC Profile** | `company_id`, `beneficial_owner`, `risk_rating`, `kyc_verified_date`, `suspicious_flag` | Hồ sơ nhận biết khách hàng & đánh giá rủi ro AML | Yes | Lưu trữ theo thời hạn luật định `[VERIFY]` | Luật Phòng, chống rửa tiền `[VERIFY]` |
| **Work Queue Item** | `item_id`, `company_id`, `source_channel` (Email/Chat), `file_ref`, `due_date`, `maker_id`, `checker_id`, `status` | Công việc từ chứng từ thu thập đến khi *Checker* duyệt | Yes | `maker_id != checker_id` | Kiểm soát nội bộ (SoD) |

---

## 5. Business Rules & Calculations (Worked Examples in VND)

1. **Quản lý tải nhân sự & Phí dịch vụ (`BR-PRAC-001`):**
   - *Ví dụ:* Nhân viên A phụ trách 10 *clients*, tổng phí dịch vụ tháng = `10 × 5,000,000 = 50,000,000 VND`. Nếu phát sinh dịch vụ ngoài phạm vi (ví dụ: hoàn thuế GTGT, phí `15,000,000 VND`), hệ thống ghi nhận *Out-of-scope Fee* để *Firm Owner* theo dõi doanh thu thực tế theo từng *client*.
2. **Cảnh báo Deadline Calendar (`BR-PRAC-002`):** Tổng hợp toàn bộ hạn nộp VAT, CIT, PIT, BCTC của tất cả *clients* trên một màn hình điều phối; tự động cảnh báo trước `7 / 3 / 1` ngày và tô đỏ nếu quá hạn.
3. **AML Compliance & Reporting (`BR-PRAC-003` — `Luật Phòng, chống rửa tiền 14/2022/QH15 Điều 4.2.d, 9.3.d, 24–26, 38` & `NĐ 132/2026/NĐ-CP Điều 3 / Điều 35a`):** Công ty kinh doanh dịch vụ kế toán là **đối tượng báo cáo**; hệ thống phải hỗ trợ lưu quy định nội bộ PCRT (Điều 24), hồ sơ KYC & phân loại rủi ro khách hàng (Điều 9.3.d; `NĐ 132/2026 Đ35a.1`), gắn cờ giao dịch giá trị lớn / giao dịch đáng ngờ để lập **báo cáo gửi Ngân hàng Nhà nước Việt Nam (SBV)** (Điều 25–26; không báo cáo bị phạt theo `NĐ 132/2026 Đ35a.5`), giám sát giao dịch đặc biệt (`Đ35a.4`), và lưu trữ bảo mật tối thiểu **05 năm** (Điều 38; `Đ35a.2.c`). *(Lưu ý: phạt tổ chức gấp `02` lần mức phạt cá nhân theo `NĐ 132/2026 Đ2 / Đ6.2`.)*

---

## 6. Journal Entry Matrix (Circular 99/2025 vs. Circular 133/2016)

*(Áp dụng khi công ty dịch vụ kế toán ghi nhận doanh thu phí dịch vụ của chính mình trên hệ thống)*:

| Event | Debit | Credit | Amount Basis | VAT / CIT Effect | Source Document | TT 133/2016 Difference |
|---|---|---|---|---|---|---|
| **Ghi nhận doanh thu phí dịch vụ kế toán** | TK 131 / 112 `[VERIFY]` | TK 5113 `[VERIFY]`<br>TK 33311 `[VERIFY]` | Phí dịch vụ theo hợp đồng + VAT | Phát sinh VAT đầu ra & DT tính CIT | Hóa đơn dịch vụ + Hợp đồng | Tương tự |

---

## 7. Tax Impact & Return Mapping

- **Tư cách hành nghề & Trách nhiệm thuế:** Lưu trữ thông tin chứng chỉ kế toán viên / đăng ký hành nghề dịch vụ kế toán theo **Luật Kế toán 88/2015/QH13 Điều 57–66** & **NĐ 174/2016/NĐ-CP**.
- **AML Record Keeping (`Luật 14/2022/QH15 Điều 38`):** Lưu trữ hồ sơ KYC, kết quả phân tích và báo cáo giao dịch gửi NHNN tối thiểu **05 năm** kể từ ngày kết thúc giao dịch / đóng tài khoản / phát sinh giao dịch.

---

## 8. Vouchers, Ledgers, Reports & Printed Forms

- **Forms:** Phiếu tiếp nhận khách hàng (*Onboarding Checklist*), Phiếu bàn giao nhân sự (*Staff Handover Form*), Biên bản bàn giao dữ liệu thanh lý (*Exit Export Manifest*).
- **Reports:** Bảng tổng hợp *Deadline Calendar* toàn công ty, Báo cáo hiệu suất theo nhân viên (~10 *clients*/người), Báo cáo trạng thái *Maker-Checker*, Báo cáo rà soát *KYC/AML*.

---

## 9. Integrations & Import/Export

- **Import:** Kéo thả hàng loạt file (PDF, ảnh, Excel, XML) thu thập từ Email/Zalo/Chat vào *Work Queue* của đúng *client company*.
- **Exit Export:** Xuất gói dữ liệu độc lập khi khách hàng chấm dứt hợp đồng gồm: Toàn bộ Sổ cái, Sổ chi tiết, BCTC, Tờ khai thuế (XML/PDF), và toàn bộ file chứng từ đính kèm kèm *hash* kiểm tra toàn vẹn.

---

## 10. Controls, Audit Trail, Period-Lock Behaviour

- **Strict Client Data Isolation:** Mọi truy vấn dữ liệu bắt buộc kiểm tra `user_id` có quyền trên `company_id` mục tiêu hay không; cấm tuyệt đối truy cập chéo *tenant*.
- **Staff Offboarding:** Khi đánh dấu nhân sự nghỉ việc, hệ thống **thu hồi quyền truy cập ngay lập tức** trên toàn bộ ~10 *clients* và yêu cầu *Firm Owner / Chief Accountant* chuyển giao sang nhân sự mới (ghi *Audit Log*).

---

## 11. Requirements & Acceptance Criteria

- **BR-PRAC-001 (MUST):** Hệ thống **MUST** cô lập tuyệt đối dữ liệu theo `company_id`; nhân viên chỉ truy cập được đúng danh sách *clients* được phân công.
  - *AC (Negative):* **Given** Nhân viên A được gán *Clients 1–10*, **When** Nhân viên A gọi API/mở màn hình của *Client 11*, **Then** hệ thống từ chối (`403 Forbidden`) và ghi *Audit Log*.
  - *Related BRs:* ↔ `BR-NFR-008`, `BR-COMP-002`. **Authoritative for implementation & tests: `BR-PRAC-001`** (tenant `company_id` isolation, `POC-03`).
- **BR-PRAC-002 (MUST):** Quy trình *Maker-Checker* **MUST** chặn người lập (*Maker*) tự phê duyệt (*Checker*) trên cùng một *Work Queue Item*.
  - *AC (Negative):* **Given** Nhân viên A là *Maker* của tờ khai VAT tháng 11 *Client 1*, **When** Nhân viên A bấm *Approve (Checker)*, **Then** hệ thống từ chối (`SOD_VIOLATION`).
  - *Related BRs:* ↔ `BR-NFR-008`, `BR-COMP-002`. **Authoritative for implementation & tests: `BR-PRAC-002`** (`Maker != Checker`, [ADR-0006](../adr/0006-sod-approval-threshold.md)).
- **BR-PRAC-003 (MUST):** Khi thực hiện *Staff Offboarding*, quyền truy cập của nhân sự đó **MUST** bị thu hồi tức thì và có chức năng chuyển giao hàng loạt *clients* sang người mới.
  - *AC:* **Given** Nhân viên A nghỉ việc, **When** *Firm Owner* bấm *Offboard & Reassign to Nhân viên B*, **Then** Nhân viên A không thể đăng nhập/xem dữ liệu nữa, và Nhân viên B thấy đủ 10 *clients* trong *Deadline Calendar*.

---

## 12. Open Questions & Verified Baseline

- **Đã xác minh (`2026-12-07`):** **Luật Kế toán 88/2015/QH13 Điều 57–66** & **NĐ 174/2016/NĐ-CP** (điều kiện kinh doanh dịch vụ kế toán, tiêu chuẩn người hành nghề); **Luật Phòng, chống rửa tiền 14/2022/QH15 Điều 4.2.d, 9.3.d, 24–26, 38** (KYC, quy định nội bộ, báo cáo NHNN/SBV, lưu trữ 05 năm) & **NĐ 132/2026/NĐ-CP Điều 3 / Điều 35a** (bổ sung Mục 8 xử phạt VPHC về PCRT trong kinh doanh dịch vụ kế toán; tổ chức phạt gấp `02` lần cá nhân theo `Đ6.2`).
- **Open Question:** Khi thực hiện *Exit Export* cho khách hàng rời đi, hệ thống có cần tự động khóa/lưu trữ (*Archive*) *tenant* đó ở chế độ *Read-only* vĩnh viễn để phục vụ thanh tra thuế sau này không?
