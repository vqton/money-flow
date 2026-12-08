# Module MIG — Data Migration, Cutover & UAT (Chuyển đổi dữ liệu, Go-Live & Nghiệm thu)

---

## 1. Objective, Scope, Out of Scope

- **Objective:** Đảm bảo quá trình chuyển đổi dữ liệu từ phần mềm cũ (**MISA AMIS, Fast Accounting, Bravo ERP**, Excel) sang **Money Flow** an toàn, chính xác 100% số dư, và chuyển đổi giữa **TT 133/2016 ↔ TT 99/2025** (nguồn dữ liệu đã theo TT 99/2025 hoặc TT 133/2016 — xem `ASM-MIG-001`; chuyển đổi TT 200 → TT 99 không thuộc phạm vi, xem `BR-MIG-003`), kèm kế hoạch *Parallel Run*, *Cutover*, *Rollback* và *UAT Sign-off*.
- **In Scope:**
  - *Import & Export* đa định dạng: `xlsx`, `csv`, `xls`, `json`, `xml`.
  - *Opening Balance Load* (GL, Tiền mặt/Ngân hàng, AP, AR, Kho, TSCĐ/CCDC, Thuế còn được khấu trừ/lỗ chuyển kỳ sau).
  - ~~*Circular 200 to 99 Account Conversion* theo **Điều 29 TT 99/2025** `[VERIFY]` kèm bảng ánh xạ (*Mapping Table*) và đối chiếu khớp (*Tie-out*).~~ — **Closed – Out of scope (obsolete)**, xem `BR-MIG-003` (2026-12-08).
  - *Regime Switch* giữa **TT 133/2016** và **TT 99/2025** tại thời điểm đầu năm tài chính.
  - *Validation & Rejection Reports* (kiểm tra trước khi nạp *dry-run*, báo cáo lỗi chi tiết từng dòng).
  - *Parallel Run*, *Cutover*, *Rollback*, *Training*, *UAT Plan & Sign-off Criteria*.
- **Out of Scope:**
  - **Chuyển đổi TT 200/2014 → TT 99/2025** (`BR-MIG-003`, đóng 2026-12-08): hệ thống không bao giờ ghi sổ theo TT 200 và không cung cấp chức năng chuyển đổi TT 200 → TT 99.
  - Chuyển đổi dữ liệu chứng từ chi tiết của các năm tài chính đã khóa từ 5–10 năm trước (chỉ lưu trữ gói *archive* hoặc nạp số dư đầu kỳ tại ngày *Cutover*).

---

## 2. Migration Process Flow (Mermaid)

```mermaid
flowchart LR
  M1["1. Export dữ liệu từ MISA/Fast/Bravo (xlsx/xml/csv)"] --> M2["2. Dry-Run Validation & Rejection Report"]
  M2 -- "Có lỗi" --> M3["Sửa file nguồn & Import lại"]
  M2 -- "0 lỗi" --> M4["3. Regime Switch TT 133 ↔ TT 99 (BR-MIG-004)"]
  M4 --> M5["4. Nạp Opening Balance & Tie-out = 0 chênh lệch"]
  M5 --> M6["5. Parallel Run (1–2 kỳ) & UAT"]
  M6 -- "Đạt Exit Criteria" --> M7["6. Cutover & Go-Live (Backup trước Go-Live)"]
  M6 -- "Lỗi nghiêm trọng" --> M8["Rollback về bản Backup trước Cutover"]
```

---

## 3. Import / Export Formats & Opening Balance Load

- **Supported Formats (`BR-MIG-001`):** Hỗ trợ nhập/xuất `xlsx`, `xls`, `csv`, `json`, `xml` (riêng XML phục vụ Hóa đơn điện tử & Tờ khai thuế; JSON/XLSX phục vụ *Exit Export* và chuyển đổi danh mục/số dư).
- **Opening Balance Load (`BR-MIG-002`):** Nạp số dư đầu kỳ tại ngày *Cutover* theo đúng trình tự:
  1. Danh mục (*COA, Customers, Suppliers, Items, Warehouses, Fixed Assets*).
  2. Số dư chi tiết phân hệ (*Cash/Bank, AP, AR, INV, FA, Tax Loss/VAT Deductible*).
  3. Bảng cân đối phát sinh tổng hợp GL — kiểm tra bắt buộc `Tổng Nợ đầu kỳ == Tổng Có đầu kỳ` và `Tổng chi tiết phân hệ == Số dư TK tổng hợp GL`.

---

## 4. Regime Switch, Receipt Cutover & Closed Item `BR-MIG-003` (TT 200 → TT 99)

> **`BR-MIG-003` — Status: Closed – Out of scope (obsolete)** (closed `2026-12-08`, decided by Vincent).
> **Lý do:** Go-live là `01/07/2027`; TT 99/2025 áp dụng từ đầu năm 2026 nên tại thời điểm Cutover mọi sổ của *client* đã theo TT 99 hoặc TT 133. Hệ thống không ghi sổ theo TT 200 và không chuyển đổi TT 200 → TT 99 (xem `ASM-MIG-001`). ID được giữ để truy vết, không tái sử dụng.
> **Nguyên văn gốc (gạch ngang, không còn hiệu lực):**
>
> - ~~**Quy tắc chuyển đổi (`BR-MIG-003` — `TT 99/2025/TT-BTC Điều 29.1 & Điều 30`):** Hệ thống cung cấp **Conversion Mapping Table** cấu hình sẵn (có thể tùy chỉnh bởi *Chief Accountant* kèm *Quy chế hạch toán kế toán* theo Điều 11.2), thực hiện đầy đủ các chuyển đổi bắt buộc tại **Điều 29.1** (TK 138 BCC → `2281`; TK 2413 nâng cấp/cải tạo chưa hoàn thành → `2414`; TK 338 cổ tức/lợi nhuận phải trả → `332`; TK 441 & 466 → `4118`; chuyển chi tiết `111, 112, 113, 121, 153, 154, 156, 211, 212, 213`).~~
> - ~~Mọi số dư TK cũ theo TT 200/2014 được kết chuyển sang TK mới theo TT 99/2025 tại thời điểm `01/01/YYYY` (đầu năm tài chính áp dụng TT 99/2025), tạo **Biên bản đối chiếu số dư (*Tie-out Report*)** chứng minh `Tổng Tài sản = Tổng Nguồn vốn` không đổi.~~
> - ~~Bảng ánh xạ TK cũ (TT 200/2014) → TK mới (TT 99/2025 Điều 29.1): giữ nguyên mã 1:1; `138 → 2281`, `2413 → 2414`, `338 → 332`, `441, 466 → 4118`.~~

**Assumption `ASM-MIG-001`:** Dữ liệu nguồn đã theo TT 99/2025 hoặc TT 133/2016 tại `30/06/2027`. Hệ thống **không** cung cấp chuyển đổi TT 200 → TT 99. *Client* còn sổ theo TT 200 phải được làm sạch/chuyển đổi trước khi import (tiêu chí chọn *pilot client*, xem [PILOT_SELECTION.md](../pilot/PILOT_SELECTION.md)).

- **Chuyển đổi biên lai (`NĐ 254/2026 Điều 44.2`) — lưu ý Cutover (không thuộc `BR-MIG-003`):** Khóa và tiêu hủy biên lai giấy tự in/đặt in theo NĐ 123/2020 sau `31/12/2026`, chuyển sang biên lai điện tử từ `01/01/2027`.
- **Regime Switch (TT 133/2016 ↔ TT 99/2025) (`BR-MIG-004`):** Chỉ cho phép chuyển chế độ tại ngày đầu tiên của *Fiscal Year* mới; khóa toàn bộ năm tài chính cũ theo chế độ cũ.


---

## 5. Validation & Rejection Reports

- **Dry-Run Validation (`BR-MIG-005`):** Trước khi ghi vào sổ chính thức, hệ thống chạy kiểm tra toàn bộ file import và xuất **Rejection Report** (Excel/CSV) chỉ rõ: `Số dòng`, `Tên cột`, `Giá trị lỗi`, `Mã lỗi` (ví dụ: sai định dạng ngày, thiếu MST, `Debit != Credit`, âm tồn kho đầu kỳ, trùng mã đối tượng).

---

## 6. Parallel Run, Cutover, Rollback & Training

- **Parallel Run:** Chạy song song **Money Flow** với phần mềm cũ (MISA/Fast/Bravo) trong **1–2 kỳ kế toán** (1–2 tháng) trên tối thiểu 3–5 *client companies* đại diện (cả TT 99/2025 & TT 133/2016, *Trading* & *Services*). Đối chiếu khớp 100% *Trial Balance*, Tờ khai VAT, Bảng lương.
- **Cutover (`01/07/2027`):**
  1. Khóa sổ kỳ cũ trên phần mềm cũ.
  2. Chụp *Backup* toàn bộ hệ thống Money Flow trước khi nạp số dư chính thức.
  3. Nạp *Opening Balance* & chạy *Tie-out Report* (chênh lệch = 0 VND).
- **Rollback Plan:** Nếu phát hiện lỗi nghiêm trọng không thể khắc phục trong **4 giờ (RTO)** tại ngày *Cutover*, *System Admin* khôi phục ngay bản *Backup* trước *Cutover* và tiếp tục ghi nhận tạm trên phần mềm cũ.
- **Training:** Đào tạo thực hành theo vai trò (*Junior Data Entry*, *Client-facing Accountant*, *Chief Accountant*, *System Admin*) tối thiểu 2 tuần trước *Go-live*.

---

## 7. UAT Plan & Sign-off Criteria

| Hạng mục UAT | Kịch bản kiểm thử bắt buộc | Tiêu chí đạt (Sign-off Criteria) | Người ký duyệt |
|---|---|---|---|
| **1. Tenant Isolation & SoD** | Kiểm thử truy cập chéo 10 *clients*; *Maker* tự *Approve* | **0** rò rỉ dữ liệu; **100%** chặn *SoD* | Firm Owner, System Admin |
| **2. Migration & Tie-out** | Import từ MISA/Fast/Bravo (nguồn đã theo TT 99/TT 133, `ASM-MIG-001`) | Chênh lệch số dư = **0 VND** | Chief Accountant |
| **3. Core & Tax Accuracy** | Chạy đủ *R2R, P2P, O2C, INV, FA, PAY, TAX, CLOSE* | Khớp **100%** với bộ số liệu chuẩn của *Parallel Run* | Chief Accountant, Auditor |
| **4. Backup & Restore Drill** | Giả lập sự cố và khôi phục từ *Offline Backup* | Khôi phục thành công trong **≤ 4 giờ (RTO)**, mất dữ liệu **0** | System Admin, Firm Owner |

---

## 8. Open Questions & Verified Baseline

- **Đã xác minh (`2026-12-07`):** **NĐ 254/2026 Điều 44.2** (chấm dứt biên lai giấy từ `01/01/2027`). *(Trích dẫn TT 99/2025 Điều 29.1 & Điều 30 cho `BR-MIG-003` không còn được dùng — `BR-MIG-003` đã đóng ngày `2026-12-08`.)*
- **Open Question:** Danh sách 3–5 *client companies* thí điểm cho giai đoạn *Parallel Run* (trước Go-live `01/07/2027`) là những công ty nào?
