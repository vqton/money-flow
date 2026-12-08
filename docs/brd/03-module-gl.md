# Module GL — General Ledger (Sổ cái)

---

## 1. Objective, Scope, Out of Scope

- **Objective:** Quản lý khung pháp lý – kế toán nền tảng cho từng *client company* (cô lập *tenant*), đảm bảo hạch toán kép (`Debit = Credit > 0`), đa chế độ (**TT 99/2025** & **TT 133/2016**), đa tiền tệ quy đổi VND, phân tích đa chiều, khóa kỳ bất biến và kết chuyển cuối kỳ chuẩn kiểm toán.
- **In Scope:**
  - *Company Profile*, chọn & chuyển đổi chế độ kế toán (*Regime Selection & Change*), *Fiscal Year*.
  - *Accounting Currency* (VND hoặc ngoại tệ đủ điều kiện & quy đổi ra VND).
  - *Chart of Accounts (COA)* có kiểm soát tài khoản chi tiết/tùy chỉnh + lưu trữ **Quy chế/Chính sách kế toán nội bộ** (*Internal Accounting Policy Document*) theo yêu cầu của TT 99/2025 `[VERIFY]`.
  - *Analytic Dimensions* (khoản mục phí, bộ phận, hợp đồng, dự án, đối tượng).
  - *Opening Balances* (số dư đầu kỳ; không có chuyển đổi từ TT 200/2014 — `ASM-MIG-001`).
  - *Manual & Recurring Journals*, *Allocations* (phân bổ chi phí trả trước/chi phí chung).
  - *Branches & Intercompany Elimination* (hạch toán chi nhánh phụ thuộc/độc lập & loại trừ nội bộ).
  - *Error Correction after Posting* (điều chỉnh/hủy không xóa vật lý), *Numbering*, *Books* (Sổ cái, Nhật ký chung), *Closing Entries*.
- **Out of Scope:**
  - Chi tiết nghiệp vụ kho, tài sản cố định, tiền lương (thuộc module chuyên biệt, chỉ đẩy bút toán tổng hợp sang GL).
  - Hợp nhất BCTC tập đoàn đa pháp nhân (*Consolidation* ngoài phạm vi chi nhánh nội bộ).

---

## 2. Actors, Permissions, Segregation of Duties

| Actor | Quyền chính trên Module GL | Hạn chế / SoD |
|---|---|---|
| **Firm Owner** | Xem tổng quan tiến độ khóa sổ các *clients*; duyệt thay đổi *Company Profile* trọng yếu. | Không trực tiếp *Post/Void* bút toán. |
| **Chief Accountant** | Cấu hình *Regime*, *Fiscal Year*, *COA* + tải lên *Internal Accounting Policy*; duyệt *Post* (vượt hạn mức), *Void*, *Period Close/Reopen*, *Closing Entries*. | Không tự xóa vật lý dữ liệu; mọi *Reopen* ghi *Audit Log*. |
| **Client-facing Accountant** | Lập *Manual/Recurring/Allocation Journals* (*Draft/Post* trong hạn mức), nhập *Opening Balance*, chạy *Books/Reports* cho ~10 *clients* được giao. | Chỉ thấy *clients* được phân công; không được *Reopen Period*. |
| **Junior Data Entry** | Tạo *Draft Journal*, đính kèm chứng từ. | **Cấm** *Post*, *Void*, sửa *COA*, *Close/Reopen Period*. |
| **System Admin** | Quản trị *tenant*, *backup/restore*, phân quyền *user–company*. | **Cấm** tạo/sửa/hủy bút toán & khóa kỳ. |
| **Auditor / Tax Officer** | *Read-only* toàn bộ sổ sách, *Audit Log*, *Policy Document*, chứng từ đính kèm. | Không có quyền ghi/sửa. |

---

## 3. Process Flow (Mermaid)

```mermaid
flowchart LR
  subgraph Normal["Normal Path"]
    N1["Lập bút toán (Draft)"] --> N2["Kiểm tra cân bằng, COA, Period Open"]
    N2 --> N3["Phê duyệt & Ghi sổ (Posted)"]
    N3 --> N4["Cập nhật Sổ cái & Audit Log"]
  end
  subgraph Exception["Exception Path"]
    E1["Kỳ đã khóa / Mất cân bằng / Thiếu Policy"] --> E2["Chặn thao tác (422) & Cảnh báo"]
  end
  subgraph Correction["Correction & Reversal Path"]
    C1["Phát hiện sai sót sau Post"] --> C2{"Kỳ còn mở?"}
    C2 -- "Có" --> C3["Tạo bút toán đảo (Reversal) / Void kèm lý do"]
    C2 -- "Không" --> C4["Chief Accountant Reopen (có Audit Log) hoặc Bút toán điều chỉnh kỳ hiện tại"]
  end
  N2 --> E1
  N3 --> C1
```

---

## 4. Master Data & Field List

| Entity | Field | Meaning | Mandatory | Validation | Legal Source |
|---|---|---|---|---|---|
| **Company Profile** | `company_id`, `tax_code`, `name`, `regime` | Định danh & chế độ kế toán (TT 99/2025 hoặc TT 133/2016) | Yes | `tax_code` đúng định dạng; `regime` khóa theo *fiscal year* | Luật KT 88/2015 `[VERIFY]`, TT 99/2025 `[VERIFY]`, TT 133/2016 `[VERIFY]` |
| **Fiscal Year** | `fiscal_year`, `start_date`, `end_date` | Năm tài chính (thường 01/01–31/12 hoặc lệch) | Yes | 12 tháng liên tục, không chồng lấn | Luật KT 88/2015 `[VERIFY]` |
| **Currency** | `functional_currency`, `is_foreign_eligible` | Đồng tiền hạch toán (VND hoặc ngoại tệ đủ điều kiện) | Yes | Tỷ giá > 0 (`Decimal`); quy đổi VND bắt buộc cho BCTC | Luật KT 88/2015 `[VERIFY]`, TT 99/2025 `[VERIFY]` |
| **COA** | `account_code`, `name`, `normal_balance`, `is_custom`, `policy_doc_ref` | Tài khoản kế toán & tài liệu chính sách nội bộ nếu tùy chỉnh | Yes | Không trùng mã; `is_custom = true` bắt buộc có `policy_doc_ref` | TT 99/2025 `[VERIFY]`, TT 133/2016 `[VERIFY]` |
| **Analytic Dimension** | `dim_type` (Dept/Project/Contract), `dim_code` | Chiều phân tích quản trị | No | Theo cấu hình *company*; bắt buộc nếu tài khoản yêu cầu | Management View |
| **Branch** | `branch_id`, `is_dependent`, `intercompany_flag` | Chi nhánh hạch toán phụ thuộc / độc lập | No | Dùng cho loại trừ nội bộ (*elimination*) | TT 99/2025 `[VERIFY]` |

---

## 5. Business Rules & Calculations (Worked Examples in VND)

1. **Zero-Sum & Decimal Precision (`BR-GL-001`):** Mọi bút toán phải có $\ge 2$ dòng, $\sum \text{Debit} = \sum \text{Credit} > 0$, không dùng `float`.
2. **Quy đổi ngoại tệ (`BR-GL-002`):**
   - *Ví dụ:* Công ty nhận tiền khách hàng 10,000 USD, tỷ giá giao dịch thực tế = 25,400 VND/USD → Ghi nhận VND = `10,000 × 25,400 = 254,000,000 VND`. Khi thanh toán công nợ tỷ giá ghi sổ 25,200 VND/USD (`252,000,000 VND`), chênh lệch tỷ giá lãi = `2,000,000 VND`.
   - *Tax vs. Accounting:* Lãi/lỗ tỷ giá **đã thực hiện** tính vào thu nhập/chi phí chịu thuế; lãi/lỗ đánh giá lại cuối kỳ (**chưa thực hiện**) tách riêng để điều chỉnh CIT `[VERIFY: điều khoản CIT hiện hành]`.
3. **Phân bổ chi phí (`BR-GL-003`):**
   - *Ví dụ:* Chi phí thuê văn phòng trả trước 120,000,000 VND cho 12 tháng → Mỗi tháng phân bổ `120,000,000 / 12 = 10,000,000 VND` (làm tròn đồng VND, phần dư dồn vào kỳ cuối).
4. **Loại trừ nội bộ (`BR-GL-004`):** Giao dịch bán hàng/điều chuyển giữa Chi nhánh A và Chi nhánh B thuộc cùng *company* phải gắn cờ `intercompany = true` để loại trừ khi lên BCTC tổng hợp công ty.

---

## 6. Journal Entry Matrix (Circular 99/2025 vs. Circular 133/2016)

| Event | Debit | Credit | Amount Basis | VAT / CIT Effect | Source Document | TT 133/2016 Difference |
|---|---|---|---|---|---|---|
| **Nhập số dư đầu kỳ** | TK Tài sản | TK Nguồn vốn / Công nợ | Số dư chốt kỳ trước (VND) | Không phát sinh thuế | Biên bản bàn giao / BCTC kỳ trước | Hệ thống TK chi tiết khác `[VERIFY: bảng đối chiếu]` |
| **Phân bổ chi phí trả trước** | TK Chi phí (641/642...) `[VERIFY]` | TK Chi phí trả trước (242) `[VERIFY]` | `Tổng giá trị / Số kỳ` | Được trừ CIT nếu đủ hóa đơn, phục vụ SXKD | Bảng tính phân bổ | TT 133 dùng nhóm TK chi phí 642 `[VERIFY]` |
| **Đánh giá lại FX cuối kỳ (Lãi)** | TK Tiền / Phải thu gốc ngoại tệ | TK Chênh lệch tỷ giá (413) `[VERIFY]` | `(Tỷ giá cuối kỳ - Tỷ giá ghi sổ) × Nguyên tệ` | **Chênh lệch tạm thời/vĩnh viễn** khi tính CIT `[VERIFY]` | Bảng đánh giá lại FX | Tương tự về nguyên tắc `[VERIFY]` |
| **Kết chuyển cuối kỳ (Lãi/Lỗ)** | TK Doanh thu / Chi phí / XĐKQKD `[VERIFY]` | TK XĐKQKD / Lợi nhuận sau thuế chưa phân phối `[VERIFY]` | Tổng phát sinh thuần trong kỳ | Cơ sở lập tờ khai quyết toán CIT | Phiếu kế toán kết chuyển | Mã TK kết chuyển chi tiết theo TT 133 `[VERIFY]` |

---

## 7. Tax Impact & Return Mapping

- **Tách bạch 3 lớp:** Mọi bút toán GL đều lưu trạng thái phục vụ *Accounting Treatment*, *Tax Treatment* (gắn cờ chi phí không được trừ, doanh thu tính thuế khác kỳ kế toán), và *Management View* (theo *Analytic Dimensions*).
- **Chênh lệch tạm thời / vĩnh viễn:** Đánh giá lại FX cuối kỳ, trích trước chi phí chưa có hóa đơn, khấu hao vượt khung được gắn thẻ để tự động tổng hợp lên phụ lục điều chỉnh lợi nhuận kế toán → thu nhập chịu thuế CIT `[VERIFY: mẫu tờ khai CIT hiện hành]`.

---

## 8. Vouchers, Ledgers, Reports & Printed Forms

- **Vouchers:** Phiếu kế toán (*General Journal Voucher*), Bảng phân bổ (*Allocation Sheet*), Phiếu kết chuyển (*Closing Voucher*).
- **Ledgers & Books:** Sổ Nhật ký chung (*General Journal*), Sổ Cái (*General Ledger*) theo từng tài khoản, Sổ chi tiết tài khoản, Sổ chi tiết theo *Analytic Dimension* & nguyên tệ.
- **Reports:** Bảng cân đối phát sinh (*Trial Balance*), **Báo cáo tình hình tài chính** (`Mẫu số B 01 - DN` theo TT 99/2025 Điều 17), **Báo cáo kết quả hoạt động kinh doanh** (`Mẫu số B 02 - DN`), **Báo cáo lưu chuyển tiền tệ** (`Mẫu số B 03 - DN`), **Bản thuyết minh BCTC** (`Mẫu số B 09 - DN`).

---

## 9. Integrations & Import/Export

- **Import:** Nhập số dư đầu kỳ, danh mục tài khoản tùy chỉnh, bảng bút toán từ Excel/CSV (chuyển đổi từ MISA AMIS, Fast Accounting, Bravo ERP) với bước *dry-run validation* trước khi lưu.
- **Export:** Xuất Sổ cái, Nhật ký chung, Bảng cân đối phát sinh ra Excel/PDF; xuất gói dữ liệu lưu trữ độc lập theo *company* và *fiscal year*.

---

## 10. Controls, Audit Trail, Period-Lock Behaviour

- **Numbering:** Đánh số chứng từ tự động theo mẫu cấu hình (ví dụ `PKT-YYYY-NNNN`), không trùng lặp trong cùng *company* và *fiscal year*, có cảnh báo nếu nhảy số.
- **Audit Trail:** Ghi nhận bất biến mọi sự kiện: `CREATE`, `POST`, `VOID`, `PERIOD_CLOSE`, `PERIOD_REOPEN`, `COA_CHANGE`, `POLICY_UPLOAD` (ai, lúc nào, giá trị trước/sau, lý do).
- **Period-Lock:** Kỳ đã khóa chặn 100% thao tác thêm/sửa/hủy chứng từ (`422 PERIOD_CLOSED`). Mở lại kỳ chỉ dành cho **Chief Accountant**, bắt buộc nhập lý do.

---

## 11. Requirements & Acceptance Criteria

- **BR-GL-001 (MUST):** Hệ thống **MUST** cô lập hoàn toàn dữ liệu GL theo `company_id` và áp dụng đúng chế độ kế toán (`TT 99/2025` hoặc `TT 133/2016`) theo từng *fiscal year*.
  - *AC:* **Given** Nhân viên A chỉ được gán 10 *clients*, **When** truy vấn Sổ cái của *client* thứ 11, **Then** hệ thống từ chối (`403 Forbidden`) và ghi *Audit Log*.
- **BR-GL-002 (MUST):** Hệ thống **MUST** từ chối mọi bút toán có `Debit != Credit` hoặc `Debit <= 0` hoặc nằm trong kỳ đã khóa.
  - *AC (Negative):* **Given** kỳ `2026-10` đã khóa, **When** kế toán *Post* bút toán ngày `2026-10-15` trị giá `10,000,000 VND`, **Then** hệ thống trả lỗi `PERIOD_CLOSED` và không ghi sổ.
- **BR-GL-003 (MUST):** Khi thêm/sửa tài khoản tùy chỉnh dưới chế độ TT 99/2025 (**Điều 11.2**), hệ thống **MUST** yêu cầu đính kèm *Quy chế hạch toán kế toán* (nêu rõ sự cần thiết của việc sửa đổi, bổ sung và trách nhiệm của doanh nghiệp trước pháp luật).
  - *AC (Boundary):* **Given** người dùng tạo TK chi tiết mới dưới TT 99/2025 nhưng chưa tải lên *Policy Document*, **When** bấm Lưu, **Then** hệ thống chặn lưu và yêu cầu đính kèm tài liệu.
- **BR-GL-004 (MUST):** Mọi sửa đổi sau *Post* **MUST** thực hiện bằng *Reversal/Void* (không xóa vật lý).
  - *AC:* **Given** bút toán `PKT-2026-0001` đã *Posted* với `50,000,000 VND`, **When** *Chief Accountant* thực hiện *Void* kèm lý do, **Then** trạng thái chuyển `VOIDED`, số dư báo cáo loại trừ bút toán này nhưng vẫn tra cứu được trong *Audit Trail*.

---

## 12. Open Questions & Verified Baseline

- **Đã xác minh (`2026-12-07`):** **TT 99/2025/TT-BTC** Điều 11.2 (Quy chế hạch toán kế toán), Điều 17 (hệ thống BCTC `B 01-DN`..`B 09-DN`), Điều 5 (thay đổi đơn vị tiền tệ), Điều 29.1 (chuyển đổi số dư tài khoản; không còn dùng cho `MIG` — `BR-MIG-003` Closed 2026-12-08); **Luật 67/2025/QH15** & **NĐ 320/2025/NĐ-CP** (chênh lệch tỷ giá).
- **Open Question:** *Client company* có nhu cầu sử dụng **đồng tiền hạch toán là ngoại tệ** ngay trong Phase 1 hay chỉ hỗ trợ **VND** trước và mở rộng ở Phase 2?
