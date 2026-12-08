# Module TAX — Tax Compliance & Reporting (Thuế & Quyết toán)

---

## 1. Objective, Scope, Out of Scope

- **Objective:** Tự động hóa tổng hợp, tính toán, kê khai và quyết toán các sắc thuế (**VAT, CIT, PIT, FCT**) cho từng *client company*, ánh xạ từng chỉ tiêu tờ khai về nguồn dữ liệu Sổ cái/Chứng từ, hỗ trợ kê khai bổ sung, quản lý phiên bản biểu mẫu theo kỳ và xuất file định dạng cơ quan thuế (CQT) chấp nhận.
- **In Scope:**
  - **VAT:** Phương pháp khấu trừ (*Credit*) & trực tiếp (*Direct*); thuế suất `0%, 5%, 8%, 10%`, Không chịu thuế (*Exempt*), Không phải kê khai tính nộp (*Non-declarable*); phân bổ VAT dùng chung (*Mixed-use Apportionment*); Hoàn thuế (*Refunds*).
  - **Điểm chuyển tiếp 8% → 10% tại `01/01/2027`:** Xử lý giao dịch vắt ngang ngày chuyển đổi (*Straddle-date*).
  - **CIT:** Tạm nộp hàng quý (*Quarterly Provisional*), Quyết toán năm (*Annual Finalisation*), các mức thuế suất (*Rate Bands*), Miễn/giảm thuế (*Exemption & 30% Reduction* `[VERIFY: điều kiện & hiệu lực]`), Chuyển lỗ (*Loss Carry-forward*), Sổ theo dõi chi phí không được trừ (*Non-deductible Expense Register*), Thuế thu nhập hoãn lại (*Deferred Tax*), Phụ lục giao dịch liên kết & Trần chi phí lãi vay (*Related-party Schedules & Interest Cap* `[VERIFY]`).
  - **PIT Returns** & **Contractor Tax (FCT)**.
  - Ánh xạ từng chỉ tiêu tờ khai về nguồn dữ liệu (*Return Line Mapping*), Tờ khai bổ sung (*Supplementary Returns*), Xuất định dạng CQT (XML chuẩn HTKK/eTax `[VERIFY]`), Quản lý phiên bản biểu mẫu theo kỳ (*Form Versioning*).
- **Out of Scope:**
  - Nộp tờ khai tự động trực tiếp lên cổng Thuế điện tử bằng chữ ký số (do *on-premise* hạn chế internet; xuất file XML để kế toán/khách hàng ký nộp).

---

## 2. Actors, Permissions, Segregation of Duties

| Actor | Quyền chính trên Module TAX | Hạn chế / SoD |
|---|---|---|
| **Junior Data Entry** | Xem bảng kê hóa đơn đầu vào/ra (*Draft*). | **Cấm** lập tờ khai chính thức, kê khai bổ sung hoặc xuất file XML nộp thuế. |
| **Client-facing Accountant** | Lập tờ khai VAT/CIT/PIT/FCT định kỳ & bổ sung, đối chiếu Sổ cái – Tờ khai cho ~10 *clients*. | Không tự ý sửa tay số liệu tờ khai tách rời khỏi sổ sách mà không có *Adjustment/Audit Log*. |
| **Chief Accountant** | Soát xét, phê duyệt tờ khai chính thức/bổ sung, duyệt *Deferred Tax* & *Related-party Schedules*, khóa kỳ khai thuế. | Mọi điều chỉnh tay trên tờ khai phải ghi lý do & *Audit Log*. |
| **Client Director** | Xem số thuế phải nộp/được khấu trừ, duyệt chi nộp thuế. | *Read-only*. |
| **Tax Officer / Auditor** | *Read-only* toàn bộ tờ khai, phụ lục, bảng kê, file XML và *drill-down* về chứng từ gốc. | Không có quyền ghi/sửa. |

---

## 3. Process Flow (Mermaid)

```mermaid
flowchart LR
  subgraph Normal["Normal Path (Periodic Return)"]
    N1["Chọn Kỳ & Phiên bản Biểu mẫu (Date-effective)"] --> N2["Tổng hợp dữ liệu từ GL/AP/AR/PAY"]
    N2 --> N3["Áp dụng Rules (8%->10%, Mixed-use, Interest Cap)"]
    N3 --> N4["Chief Accountant soát xét & Khóa kỳ thuế"]
    N4 --> N5["Xuất XML chuẩn CQT & Lưu hồ sơ"]
  end
  subgraph Exception["Straddle-date 8% -> 10% (01/01/2027)"]
    E1["Giao dịch trước 01/01/2027, xuất HĐ sau 01/01/2027"] --> E2["Áp dụng thuế suất theo quy định chuyển tiếp"]
  end
  subgraph Supplementary["Supplementary Return Path"]
    S1["Phát hiện sai sót kỳ đã nộp"] --> S2["Tạo Tờ khai bổ sung (Lần 1, 2...)"]
    S2 --> S3["Tính chênh lệch số thuế & Tiền chậm nộp (nếu tăng)"]
  end
  N3 --> E1
  N5 --> S1
```

---

## 4. Master Data & Field List

| Entity | Field | Meaning | Mandatory | Validation | Legal Source |
|---|---|---|---|---|---|
| **Tax Form Version** | `form_code`, `version`, `effective_from`, `effective_to` | Phiên bản biểu mẫu tờ khai theo kỳ | Yes | Không dùng mẫu hết hiệu lực cho kỳ mới | Luật Quản lý thuế `[VERIFY]` |
| **Tax Rate Rule** | `tax_type`, `rate`, `effective_from`, `effective_to`, `item_group` | Thuế suất *date-effective* (ví dụ 8% đến `31/12/2026`, 10% từ `01/01/2027`) | Yes | Không *hard-code* | Luật VAT & Nghị quyết giảm thuế `[VERIFY]` |
| **Non-deductible Register** | `voucher_id`, `amount`, `reason_code`, `diff_type` (Temp/Perm) | Sổ theo dõi chi phí không được trừ CIT | Yes (nếu có) | Phân loại rõ *Temporary* vs. *Permanent* | Luật CIT `[VERIFY]` |
| **Loss Carry-forward** | `loss_year`, `original_loss`, `used_amount`, `remaining_loss`, `expiry_year` | Theo dõi chuyển lỗ tối đa 5 năm `[VERIFY]` | Conditional | Không chuyển quá số năm quy định | Luật CIT `[VERIFY]` |

---

## 5. Business Rules & Calculations (Worked Examples in VND)

1. **Ranh giới 8% → 10% tại `01/01/2027` (`BR-TAX-001` — `NQ 204/2025/QH15`, `NĐ 174/2025/NĐ-CP`, `Luật 48/2024/QH15 Đ9.3`):**
   - *Ví dụ:* Dịch vụ hoàn thành nghiệm thu ngày `28/12/2026` trị giá `100,000,000 VND`, xuất hóa đơn ngày `03/01/2027`. Theo **NQ 204/2025/QH15 Điều 1–2**, mức giảm 2% (còn `8%`) áp dụng đến hết `31/12/2026` (trừ nhóm loại trừ); từ `01/01/2027` quay về mức chuẩn `10%` theo **Luật 48/2024/QH15 Điều 9.3**. Hệ thống kiểm tra ngày hoàn thành/lập hóa đơn theo quy định chuyển tiếp để áp dụng đúng `8%` hoặc `10%`.
2. **Phân bổ VAT dùng chung (*Mixed-use Apportionment*) (`BR-TAX-002` — `Luật 48/2024/QH15 Điều 14.1.b`):**
   - *Ví dụ:* Doanh thu chịu VAT = `800,000,000 VND`, Doanh thu không chịu VAT = `200,000,000 VND` (Tổng = `1,000,000,000 VND`). VAT đầu vào dùng chung = `50,000,000 VND`.
   - Tỷ lệ được khấu trừ = `800 / 1,000 = 80%` → VAT được khấu trừ = `40,000,000 VND`; phần `10,000,000 VND` không được khấu trừ hạch toán vào chi phí.
3. **CIT — Bậc thuế suất, Miễn `≤ 1 tỷ`, Chuyển lỗ 05 năm & Giảm 30% `≤ 10 tỷ` (`BR-TAX-003` — `Luật 67/2025`, `NĐ 141/2026`, `NQ 43/2026`):**
   - **Bậc thuế suất (`Luật 67/2025/QH15 Điều 10`):** `20%` (chuẩn); `15%` nếu tổng doanh thu kỳ trước liền kề `≤ 03 tỷ đồng`; `17%` nếu `> 03 tỷ đến ≤ 50 tỷ đồng`.
   - **Miễn thuế (`NĐ 141/2026/NĐ-CP Điều 2`):** Miễn CIT cho doanh nghiệp có tổng doanh thu kỳ trước liền kề `≤ 01 tỷ đồng` (kèm quy đổi nếu hoạt động `< 12 tháng` và loại trừ liên kết).
   - **Giảm 30% (`NQ 43/2026/QH16 Điều 1.2`):** Kỳ tính thuế `2026–2027`, giảm **30%** CIT phải nộp (sau khi đã trừ các ưu đãi thuế khác) cho DN có doanh thu hằng năm `≤ 10 tỷ đồng` (loại trừ DN chia, tách sau `24/08/2026` có tổng DT sau chia, tách `> 10 tỷ`).
   - **Chuyển lỗ (`Luật 67/2025 Điều 16.1`):** Tối đa liên tục **05 năm** kể từ năm tiếp theo năm phát sinh lỗ.
   - *Ví dụ:* Lợi nhuận kế toán = `500,000,000 VND`, Chi phí không được trừ (tiền mặt `≥ 5 triệu` theo `NĐ 320/2025`) = `50,000,000 VND` → Thu nhập chịu thuế = `550,000,000 VND`. Lỗ năm trước chuyển sang = `150,000,000 VND` → Thu nhập tính thuế = `400,000,000 VND`. Với thuế suất `20%` = `80,000,000 VND` (nếu thuộc diện giảm 30% theo `NQ 43/2026` thì giảm `24,000,000 VND`, còn phải nộp `56,000,000 VND`).

---

## 6. Journal Entry Matrix (Circular 99/2025 vs. Circular 133/2016)

| Event | Debit | Credit | Amount Basis | VAT / CIT Effect | Source Document | TT 133/2016 Difference |
|---|---|---|---|---|---|---|
| **Khấu trừ VAT cuối kỳ** | TK 33311 `[VERIFY]` | TK 133 `[VERIFY]` | `min(VAT đầu ra, VAT đầu vào được khấu trừ)` | Xác định số VAT phải nộp hoặc còn được khấu trừ | Tờ khai VAT kỳ | Tương tự |
| **Ghi nhận chi phí thuế CIT tạm nộp / quyết toán** | TK 8211 `[VERIFY]` | TK 3334 `[VERIFY]` | Số thuế CIT phải nộp | Không ảnh hưởng VAT; ghi nhận nghĩa vụ CIT | Tờ khai CIT | Tương tự |
| **Thuế TNDN hoãn lại (Deferred Tax)** | TK 243 (hoặc 8212) `[VERIFY]` | TK 8212 (hoặc 347) `[VERIFY]` | `Chênh lệch tạm thời × Thuế suất CIT` | Phản ánh chênh lệch tạm thời kế toán vs. thuế | Bảng tính Deferred Tax | TT 133 áp dụng theo quy định SME `[VERIFY]` |

---

## 7. Tax Impact & Return Mapping

- **Return Line Mapping:** Mỗi chỉ tiêu trên Tờ khai VAT, CIT, PIT, FCT đều có bảng ánh xạ tường minh (*traceable*) tới tài khoản GL, loại thuế suất hoặc sổ phụ (ví dụ: Chỉ tiêu `[23]` Giá trị HHDV mua vào → Tổng hợp từ Bảng kê đầu vào AP; Chỉ tiêu điều chỉnh tăng/giảm CIT → Từ *Non-deductible Expense Register*).
- **Supplementary Returns:** Hỗ trợ lập Tờ khai bổ sung (KHBS) trong thời hạn **05 năm** theo **Luật Quản lý thuế 108/2025/QH15**, tự động tính số thuế chênh lệch tăng/giảm và tiền chậm nộp **0,03%/ngày**.

---

## 8. Vouchers, Ledgers, Reports & Printed Forms

- **Returns & Schedules:** Tờ khai VAT (khấu trừ/trực tiếp), Tờ khai tạm tính/quyết toán CIT, Phụ lục chuyển lỗ, Phụ lục giao dịch liên kết, Tờ khai PIT, Tờ khai FCT, Tờ khai bổ sung (KHBS) `[VERIFY: mã mẫu biểu hiện hành]`.
- **Reports:** Sổ theo dõi chi phí không được trừ, Bảng tính phân bổ VAT dùng chung, Bảng tính *Deferred Tax*, Báo cáo đối chiếu Sổ cái – Tờ khai thuế.

---

## 9. Integrations & Import/Export

- **Export:** Xuất file **XML** đúng chuẩn định dạng của cơ quan thuế (HTKK / Cổng Thuế điện tử) theo đúng phiên bản biểu mẫu của kỳ kê khai; xuất Excel/PDF bảng kê & giải trình.

---

## 10. Controls, Audit Trail, Period-Lock Behaviour

- **Form Versioning:** Khóa biểu mẫu theo kỳ; khi mở lại tờ khai kỳ cũ luôn hiển thị đúng phiên bản biểu mẫu của kỳ đó.
- **Tax Period Lock:** Sau khi *Chief Accountant* xác nhận đã nộp tờ khai, hệ thống khóa không cho sửa chứng từ làm thay đổi số liệu kỳ thuế đó (muốn sửa phải lập Tờ khai bổ sung).

---

## 11. Requirements & Acceptance Criteria

- **BR-TAX-001 (MUST):** Hệ thống **MUST** quản lý thuế suất và biểu mẫu theo *date-effective configuration*, xử lý đúng điểm chuyển tiếp `8% → 10%` tại `01/01/2027` (**NQ 204/2025/QH15**, **Luật 48/2024/QH15 Đ9.3**), cũng như các mức thuế suất CIT (`15%/17%/20%`), miễn `≤ 1 tỷ` (**NĐ 141/2026**), giảm `30%` (**NQ 43/2026**) và trần `30% EBITDA` (**NĐ 255/2026**).
  - *AC (Boundary):* **Given** hóa đơn lập ngày `31/12/2026` và hóa đơn lập ngày `01/01/2027` cho cùng mặt hàng thuộc diện giảm thuế năm 2026, **When** lập tờ khai, **Then** hóa đơn `31/12/2026` áp dụng `8%`, hóa đơn `01/01/2027` áp dụng `10%`.
- **BR-TAX-002 (MUST):** Mọi chỉ tiêu trên tờ khai **MUST** truy xuất ngược (*drill-down*) được đến từng chứng từ gốc.
  - *AC:* **Given** chỉ tiêu tổng hợp VAT đầu vào được khấu trừ trên tờ khai tháng 11, **When** *Auditor* nhấp vào chỉ tiêu, **Then** hệ thống hiển thị danh sách chính xác các hóa đơn XML cấu thành nên con số đó.

---

## 12. Open Questions & `[VERIFY]` Items

- **Đã xác minh (`2026-12-07`):** **NQ 204/2025/QH15** & **NĐ 174/2025** (`8%` đến `31/12/2026`); **Luật 48/2024 Đ9.3** (`10%`); **Luật 67/2025** (`15%/17%/20%`, chuyển lỗ 05 năm); **NĐ 141/2026 Đ2** (miễn `≤ 1 tỷ`); **NQ 43/2026 Đ1** (giảm 30% `≤ 10 tỷ` + loại trừ chia tách); **NĐ 255/2026** (`30% EBITDA`); **Luật 108/2025** (`0,03%/ngày`, 05 năm khai bổ sung).
- `[VERIFY]` Mã biểu mẫu tờ khai VAT, CIT, PIT, FCT và chuẩn XML mới nhất của cơ quan thuế (khi có thông tư hướng dẫn chi tiết Luật 108/2025).
- **Open Question:** Với *client* áp dụng TT 133/2016, có cần theo dõi **Thuế thu nhập hoãn lại (Deferred Tax)** tự động hay chỉ theo dõi trên *Non-deductible Expense Register*?
