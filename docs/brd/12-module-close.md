# Module CLOSE — Period Close & Statutory Financial Statements (Khóa sổ & Báo cáo tài chính)

---

## 1. Objective, Scope, Out of Scope

- **Objective:** Chuẩn hóa quy trình khóa sổ tháng/quý/năm theo trình tự phụ thuộc (*Checklist*), tự động hóa đánh giá lại ngoại tệ, trích trước, đối chiếu phân hệ, khóa kỳ bất biến, và lập bộ Báo cáo tài chính (BCTC) chuẩn **TT 99/2025** & **TT 133/2016** có truy xuất ngược (*drill-down*) và trình chỉnh sửa công thức lưu vết phiên bản.
- **In Scope:**
  - *Close Checklist* có thứ tự phụ thuộc (*Dependencies*).
  - Đánh giá lại FX cuối kỳ (*FX Revaluation*), Trích trước (*Accruals*), Dự phòng (*Provisions*).
  - Đối chiếu phân hệ (*Reconciliations*: Cash, AP, AR, INV, FA, TAX vs. GL) & *Trial Balance*.
  - Khóa kỳ & Mở lại kỳ có kiểm soát (*Lock & Controlled Reopen*).
  - Bộ BCTC: **Statement of Financial Position** (Báo cáo tình hình tài chính / Bảng cân đối kế toán), **Income Statement**, **Cash Flow Statement** (Trực tiếp & Gián tiếp), **Notes** (Thuyết minh BCTC).
  - Trình bày lại số liệu so sánh khi chuyển chế độ (*Comparatives Restated for the New Regime* — ví dụ TT 133/2016 ↔ TT 99/2025; ví dụ TT 200/2014 → TT 99/2025 không còn áp dụng, xem `ASM-MIG-001`).
  - Chữ ký & Ngày phê duyệt (*Signatures & Approval Date*), theo dõi hạn nộp BCTC năm **90 ngày** (xác nhận theo loại hình doanh nghiệp `[VERIFY]`).
  - *Drill-down* từ mọi chỉ tiêu BCTC đến chứng từ gốc; *Formula Editor* có lịch sử phiên bản (*Version History*).
- **Out of Scope:**
  - Hợp nhất BCTC tập đoàn đa pháp nhân (*Group Consolidation*).

---

## 2. Actors, Permissions, Segregation of Duties

| Actor | Quyền chính trên Module CLOSE | Hạn chế / SoD |
|---|---|---|
| **Junior Data Entry** | Xem tiến độ *Close Checklist*. | **Cấm** chạy bút toán khóa sổ, khóa/mở kỳ, sửa công thức BCTC hoặc duyệt BCTC. |
| **Client-facing Accountant** | Thực hiện các bước *Checklist* (đối chiếu phân hệ, chạy FX, trích trước, lập nháp BCTC) cho ~10 *clients*. | Không được tự *Reopen Period* hoặc thay đổi công thức BCTC chuẩn. |
| **Chief Accountant** | Phê duyệt *Period Close*, thực hiện *Controlled Reopen*, sửa công thức BCTC (kèm *Version History*), ký duyệt phát hành BCTC. | Mọi *Reopen* và sửa công thức bắt buộc ghi *Audit Log* & lý do. |
| **Client Director** | Ký duyệt BCTC (*Approval Date*) & xem bộ BCTC hoàn chỉnh. | *Read-only* sổ sách. |
| **Auditor / Tax Officer** | *Read-only* toàn bộ BCTC, Thuyết minh, *Audit Log*, *Checklist* và *drill-down* chứng từ gốc. | Không có quyền ghi/sửa. |

---

## 3. Process Flow (Mermaid)

```mermaid
flowchart LR
  subgraph Checklist["Close Checklist (With Dependencies)"]
    C1["1. Khóa phân hệ phụ (CASH/AP/AR/INV/FA)"] --> C2["2. Chạy FX Revaluation, Accruals, Provisions"]
    C2 --> C3["3. Đối chiếu Phân hệ = GL & Trial Balance"]
    C3 --> C4["4. Bút toán Kết chuyển & Lập BCTC"]
    C4 --> C5["5. Chief Accountant & Director Ký duyệt -> Period Lock"]
  end
  subgraph Reopen["Controlled Reopen"]
    R1["Cần sửa kỳ đã khóa"] --> R2["Chief Accountant duyệt Reopen + Lý do + Audit Log"]
    R2 --> R3["Mở khóa -> Sửa -> Chạy lại Checklist & Lock"]
  end
  C5 --> R1
```

---

## 4. Master Data & Field List

| Entity | Field | Meaning | Mandatory | Validation | Legal Source |
|---|---|---|---|---|---|
| **Close Checklist** | `period`, `step_code`, `depends_on`, `status`, `completed_by` | Danh sách bước khóa sổ & ràng buộc thứ tự | Yes | Không cho chạy bước sau nếu bước trước chưa *Done* | Quy trình kiểm soát nội bộ |
| **FS Formula** | `report_code`, `line_code`, `formula_expr`, `version`, `effective_from`, `changed_by` | Công thức lấy số liệu chỉ tiêu BCTC theo phiên bản | Yes | Lưu toàn bộ lịch sử thay đổi (*Version History*) | TT 99/2025 `[VERIFY]`, TT 133/2016 `[VERIFY]` |
| **FS Approval** | `fiscal_year`, `preparer_name`, `chief_acct_name`, `director_name`, `approval_date`, `filing_deadline` | Chữ ký, ngày phê duyệt & hạn nộp 90 ngày | Yes | `approval_date <= filing_deadline` (cảnh báo nếu trễ) | Luật KT 88/2015 `[VERIFY]` |

---

## 5. Business Rules & Calculations (Worked Examples in VND)

1. **Đánh giá lại FX cuối kỳ (`BR-CLOSE-001`):**
   - *Ví dụ:* Cuối năm `31/12/2026`, số dư TK tiền gửi USD là `10,000 USD` (giá trị ghi sổ = `250,000,000 VND`). Tỷ giá mua của ngân hàng thương mại tại `31/12/2026` = `25,300 VND/USD` → Giá trị đánh giá lại = `253,000,000 VND`. Chênh lệch lãi tỷ giá chưa thực hiện = `3,000,000 VND`.
   - *Tax vs. Accounting:* Ghi nhận lãi `3,000,000 VND` vào TK 413 và kết chuyển vào doanh thu tài chính (`515`) theo chế độ kế toán; khi tính CIT, loại trừ phần lãi/lỗ đánh giá lại chưa thực hiện của tiền/phải thu theo quy định thuế hiện hành `[VERIFY]`.
2. **Trình bày lại số liệu so sánh (*Comparatives Restated*) (`BR-CLOSE-002`):** Khi *client* chuyển chế độ (TT 133/2016 ↔ TT 99/2025, `BR-MIG-004`) ở năm tài chính mới *(trường hợp TT 200/2014 → TT 99/2025 không còn áp dụng — `ASM-MIG-001`)*, cột "Số đầu năm / Năm trước" trên BCTC mới phải được ánh xạ (*reclassified*) theo cấu trúc chỉ tiêu của **TT 99/2025** kèm thuyết minh đối chiếu.
3. **Hạn nộp BCTC năm 90 ngày (`BR-CLOSE-003` — `Luật Kế toán 88/2015/QH13 Điều 29.3`):** Với năm tài chính kết thúc `31/12/2026`, hạn nộp **90 ngày** là `31/03/2027` (hệ thống tự động tính & cảnh báo trước 15/7/1 ngày).

---

## 6. Journal Entry Matrix (Circular 99/2025 vs. Circular 133/2016)

| Event | Debit | Credit | Amount Basis | VAT / CIT Effect | Source Document | TT 133/2016 Difference |
|---|---|---|---|---|---|---|
| **Đánh giá lại FX cuối kỳ (Lãi)** | TK 1122 / 131 `[VERIFY]` | TK 413 `[VERIFY]` | `Chênh lệch tỷ giá cuối kỳ` | Chênh lệch tạm thời/vĩnh viễn CIT `[VERIFY]` | Bảng đánh giá lại FX | Tương tự |
| **Kết chuyển chênh lệch FX (413 -> 515/635)** | TK 413 `[VERIFY]` | TK 515 `[VERIFY]` | Số dư thuần TK 413 | Tách riêng phần chưa thực hiện khi quyết toán CIT | Phiếu kế toán kết chuyển | Tương tự |
| **Trích trước chi phí (Accruals)** | TK 641 / 642 `[VERIFY]` | TK 335 `[VERIFY]` | Ước tính chi phí đã phát sinh chưa có HĐ | Loại khỏi chi phí được trừ CIT nếu đến hạn quyết toán chưa có HĐ `[VERIFY]` | Bảng tính trích trước | Tương tự |

---

## 7. Tax Impact & Return Mapping

- **CIT:** BCTC năm là căn cứ đầu vào bắt buộc để lập Tờ khai quyết toán CIT năm; mọi khoản trích trước (`335`), dự phòng (`229`), và đánh giá lại FX (`413`) chưa đủ điều kiện thuế được tự động tổng hợp lên bảng điều chỉnh lợi nhuận kế toán → thu nhập chịu thuế.

---

## 8. Vouchers, Ledgers, Reports & Printed Forms

- **Reports (Bộ BCTC đầy đủ — `TT 99/2025/TT-BTC Điều 17` & `TT 133/2016/TT-BTC`):**
  1. *Statement of Financial Position* (**Báo cáo tình hình tài chính** — `Mẫu số B 01 - DN` theo TT 99/2025; `B 01a/b - DNN` theo TT 133/2016).
  2. *Income Statement* (**Báo cáo kết quả hoạt động kinh doanh** — `Mẫu số B 02 - DN`).
  3. *Cash Flow Statement* (**Báo cáo lưu chuyển tiền tệ** — `Mẫu số B 03 - DN`, hỗ trợ cả **Direct** & **Indirect**).
  4. *Notes to Financial Statements* (**Bản thuyết minh BCTC** — `Mẫu số B 09 - DN`).
  5. *Trial Balance* (Bảng cân đối phát sinh).

---

## 9. Integrations & Import/Export

- **Export:** Xuất trọn bộ BCTC (XML chuẩn HTKK/CQT, PDF có vùng chữ ký & ngày phê duyệt, Excel có công thức).

---

## 10. Controls, Audit Trail, Period-Lock Behaviour

- **Checklist Enforcement:** Không thể bấm *Lock Period* nếu còn bước đối chiếu phân hệ bị lệch (`Subledger != GL`).
- **Drill-down:** Nhấp vào bất kỳ dòng nào trên BCTC → Xem chi tiết các tài khoản cấu thành → Nhấp vào tài khoản → Xem từng chứng từ gốc & file đính kèm.
- **Formula Editor Versioning:** Mọi chỉnh sửa công thức chỉ tiêu BCTC đều tạo phiên bản mới (`v1`, `v2`...) và lưu vết người sửa, thời gian, lý do.

---

## 11. Requirements & Acceptance Criteria

- **BR-CLOSE-001 (MUST):** Hệ thống **MUST** thực thi *Close Checklist* theo thứ tự phụ thuộc và chặn khóa sổ nếu phân hệ phụ chưa khớp GL.
  - *AC (Negative):* **Given** số dư Kho (`INV`) lệch `1,000,000 VND` so với TK 156 trên GL, **When** *Chief Accountant* bấm *Lock Period*, **Then** hệ thống chặn và báo lỗi `RECONCILIATION_MISMATCH`.
- **BR-CLOSE-002 (MUST):** Mọi chỉ tiêu trên BCTC **MUST** hỗ trợ *drill-down* đến tận chứng từ gốc.
  - *AC:* **Given** dòng "Tiền và các khoản tương đương tiền" hiển thị `500,000,000 VND`, **When** *Auditor* thực hiện *drill-down*, **Then** hệ thống liệt kê chính xác số dư từng TK 111/112 và danh sách Phiếu thu/chi cấu thành.

---

## 12. Open Questions & Verified Baseline

- **Đã xác minh (`2026-12-07`):** **TT 99/2025/TT-BTC Điều 17** (`B 01 - DN`, `B 02 - DN`, `B 03 - DN`, `B 09 - DN`) & **Điều 30** (chuyển tiếp chính sách kế toán); **Luật Kế toán 88/2015/QH13 Điều 29.3** (hạn nộp BCTC năm **90 ngày**).
- **Open Question:** Công ty có sử dụng phương pháp lập Lưu chuyển tiền tệ **Trực tiếp** hay **Gián tiếp** làm mặc định cho các *client companies*?
