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

## 7A. Mid-Year Cutover Requirements (`BR-MIG-006..012`)

> **Bối cảnh:** Go-live `01/07/2027` là cutover **giữa năm tài chính** (FY 2027 = `01/01–31/12/2027`). **Snapshot Date = `30/06/2027`**; kỳ mở đầu tiên của hệ thống mới là **`2027-07`**. Dữ liệu nguồn đã theo TT 99/2025 hoặc TT 133/2016 (`ASM-MIG-001`).
> Các BR này **bổ sung** cho `BR-MIG-002` (thứ tự nạp số dư) và `BR-MIG-005` (dry-run), không thay thế. Một *Import Batch* chỉ nhắm **đúng một client DB** (DB-per-client, [ADR-0009](../adr/0009-hybrid-architecture.md)) và đi qua **cùng luật ghi sổ** (`Debit = Credit > 0`, *Period Lock*, `audit_logs` trong cùng transaction — `03-module-gl.md` §10–11, `BR-GL-001..004`); không có đường tắt bỏ qua kiểm tra kỳ hoặc audit.
> **Nguồn:** các BR dưới đây là *operational requirement (no legal text)* trừ khi ghi rõ nguồn BRD khác. Mục nào BRD chưa quyết định được đánh dấu **`Needs owner decision`** và ghi vào [open-items.md](open-items.md) §2.

- **BR-MIG-006 (MUST) — Số dư đầu kỳ tại Snapshot Date `2027-06-30`.** *Source: operational requirement (no legal text); mở rộng `BR-MIG-002`, `03-module-gl.md` §6 "Nhập số dư đầu kỳ".* Với từng *client company*, hệ thống **MUST** nạp số dư chốt `2027-06-30` gồm: (a) GL theo tài khoản; (b) số dư chi tiết theo **khách hàng / nhà cung cấp / nhân viên** (`AR`, `AP`, `PAY`); (c) tồn kho theo **mặt hàng / kho / lô** (`INV`); (d) **TSCĐ, CCDC và chi phí trả trước** kèm hao mòn / phân bổ lũy kế (`FA`, `TK 242`); (e) số dư thuế chuyển kỳ mà BRD đã định nghĩa: lỗ chuyển kỳ (`10-module-tax.md` *Loss Carry-forward*), chênh lệch tạm thời / thuế hoãn lại (`TK 243` / `347`, xem [GLOSSARY.md](../specs/GLOSSARY.md)), thuế GTGT còn được khấu trừ (`BR-MIG-002` bước 2).
  - *AC:* **Given** *client* `C` có file số dư `2027-06-30` với `Σ Nợ = Σ Có` và tổng chi tiết phân hệ khớp tài khoản tổng hợp, **When** nạp *batch* `B1`, **Then** số dư đóng `2027-06-30` được ghi, kỳ `2027-07` ở trạng thái mở và mọi tổng chi tiết phân hệ bằng số dư TK tổng hợp tương ứng.
  - *AC (Negative):* **Given** tổng chi tiết công nợ phải thu lệch `1 VND` so với TK `131` trong file, **When** chạy *dry-run*, **Then** toàn bộ *batch* bị từ chối, *Rejection Report* nêu tài khoản và số chênh lệch, và **không** có dữ liệu nào được ghi.
- **BR-MIG-007 (MUST) — Nạp lũy kế năm `2027-01-01 → 2027-06-30` (YTD).** *Source: operational requirement (no legal text); **Locked (`D16`, `2026-12-08`)**.* Để BCTC năm, tờ khai quý và số liệu so sánh kỳ trước vẫn đúng, hệ thống **MUST** nạp dữ liệu YTD theo mức **tổng hợp từng tháng (*period summary*)**; chứng từ chi tiết là tùy chọn:

  | Phân hệ | Bắt buộc tối thiểu (period summary) | Chứng từ chi tiết |
  |---|---|---|
  | `GL` | Phát sinh Nợ/Có theo tài khoản, từng tháng (6 *Trial Balance* tháng) | Tùy chọn |
  | `CASH` | Phát sinh theo tài khoản tiền mặt / ngân hàng, từng tháng | Tùy chọn |
  | `AP` / `AR` | Chứng từ còn mở tại `2027-06-30` (đã thuộc `BR-MIG-006`) + phát sinh theo đối tượng, từng tháng | Tùy chọn |
  | `INV` | Nhập / xuất / tồn (số lượng & giá trị) theo mặt hàng / kho, từng tháng | Tùy chọn |
  | `FA` | Sổ TSCĐ / CCDC tại `2027-06-30` + chi phí khấu hao / phân bổ theo tài sản, từng tháng | Tùy chọn |
  | `PAY` | Theo nhân viên, từng tháng: thu nhập, bảo hiểm khấu trừ, thu nhập tính thuế, thuế TNCN đã khấu trừ, số người phụ thuộc (phục vụ quyết toán TNCN năm) | Tùy chọn |
  | `TAX` | Tổng hợp VAT đầu vào / đầu ra và số thuế đã tạm nộp theo tháng / quý, kèm số tham chiếu tờ khai đã nộp | Tùy chọn |

  - **Phạm vi:** quy tắc *Out of Scope* §1 (chứng từ chi tiết năm đã khóa 5–10 năm trước) **không** áp dụng cho YTD năm 2027.
  - **Cách ghi sổ:** mỗi *period summary* của *client* được ghi bằng **một *Migration Voucher* cân bằng** cho từng kỳ (`Σ Nợ = Σ Có`), đi qua `validate_voucher`; không ghi trực tiếp vào bảng số dư. *Migration Voucher* dùng loại chứng từ `MIGRATION` với dãy số riêng do server cấp, **không** chiếm dãy số chứng từ chính thức không đứt quãng của các loại chứng từ khác (`ADR-0009`, `decisions.md` D14).
  - *AC:* **Given** *client* `C` có 6 *period summary* `2027-01..06` cân bằng, **When** nạp *batch* `B2`, **Then** mỗi tháng có *Trial Balance* bằng đúng *Trial Balance* của phần mềm cũ (chênh lệch `0 VND`) và BCTC lũy kế `06/2027` tái tạo khớp số liệu cũ.
  - *AC (Negative):* **Given** *summary* tháng `2027-03` có `Σ Nợ ≠ Σ Có`, **When** *dry-run*, **Then** *batch* bị từ chối với mã lỗi `UNBALANCED_PERIOD_SUMMARY` và **không** ghi tháng nào.
- **BR-MIG-008 (MUST) — Xử lý kỳ lịch sử.** *Source: operational requirement (no legal text); `03-module-gl.md` §10 (Period-Lock), `15-module-mig.md` §6 Cutover bước 1.* Kỳ đã khóa trong phần mềm cũ (`2027-01..06`) **MUST** được nạp ở trạng thái **đã khóa**; kỳ mở đầu tiên của hệ thống mới là **`2027-07`**; số dư đóng `2027-06` **MUST** khớp *Trial Balance* đã khóa của phần mềm cũ. Thứ tự: nạp từng kỳ theo thứ tự tăng dần khi kỳ còn mở → *tie-out* kỳ đó (`BR-MIG-009`) → khóa kỳ bằng thao tác `PERIOD_CLOSE` thông thường (có `audit_logs`, `actor` do server xác định); **không** nạp vào kỳ đã khóa.
  - *AC:* **Given** `2027-01..06` đã khóa trong phần mềm cũ, **When** *batch* hoàn tất, **Then** sáu kỳ này có `is_closed = 1`, *Post* chứng từ ngày `2027-06-15` trả `422 PERIOD_CLOSED`, và kỳ `2027-07` mở.
  - *AC (Negative):* **Given** kỳ `2027-06` chưa được khóa trong phần mềm cũ tại Snapshot Date, **When** chạy *dry-run*, **Then** *batch* bị từ chối với mã lỗi `LEGACY_PERIOD_NOT_CLOSED`.
- **BR-MIG-009 (MUST) — Tie-out Report theo từng *client*.** *Source: operational requirement (no legal text); `15-module-mig.md` §3 (`BR-MIG-002`), §7 UAT hạng mục 2, [PILOT_SELECTION.md](../pilot/PILOT_SELECTION.md) §4 gate 1.* Hệ thống **MUST** xuất *Tie-out Report* gồm: tổng Nợ/Có; chênh lệch **theo từng tài khoản**; đối chiếu **sổ chi tiết ↔ tài khoản tổng hợp** (`AR`, `AP`, `PAY`, tiền / ngân hàng); đối chiếu **tồn kho** (số lượng & giá trị) với tài khoản hàng tồn kho; tổng **sổ TSCĐ / CCDC** với tài khoản tương ứng. **Tiêu chí đạt: chênh lệch không giải thích được = `0 VND` (không có ngưỡng dung sai — Locked `D16`, `2026-12-08`).** Nếu phần mềm cũ có chênh lệch làm tròn 1–2 VND, phải hạch toán dòng điều chỉnh làm tròn tường minh trong *Migration Voucher* để *Tie-out Report* vẫn đạt `0 VND`.
  - *AC:* **Given** *batch* `B1` + `B2` của *client* `C`, **When** tạo *Tie-out Report*, **Then** mọi dòng đối chiếu có chênh lệch `0 VND` và báo cáo gắn `batch_id`, thời điểm máy chủ, người tạo.
  - *AC (Negative):* **Given** tồn kho theo mặt hàng `SKU-1` lệch `1` đơn vị số lượng, **When** tạo báo cáo, **Then** trạng thái *Tie-out* là `FAILED`, nêu `SKU-1`, và hệ thống chặn bước khóa kỳ / *Go-live* cho *client* đó.
- **BR-MIG-010 (MUST) — Dry-run, nguyên tử, idempotent, có audit.** *Source: operational requirement (no legal text); mở rộng `BR-MIG-005`; [ADR-0009](../adr/0009-hybrid-architecture.md) (writer đơn, `BEGIN IMMEDIATE`).* (a) Mỗi *client* **MUST** có thể chạy *dry-run* lặp lại vào **scratch DB** với **cùng validator** như lần nạp chính thức; (b) nạp chính thức là **một transaction** trên client DB — lỗi ở bất kỳ dòng nào thì **không** để lại dữ liệu một phần; (c) nạp lại cùng `batch_id` **MUST** idempotent (không nhân đôi số dư / chứng từ); (d) mọi *batch* **MUST** ghi `audit_logs` (`IMPORT_BATCH`, `batch_id`, `actor`, kết quả) trong cùng transaction; (e) *batch* nhắm sai `company_id` / client DB bị từ chối.
  - *AC:* **Given** *batch* `B1` đã nạp thành công, **When** nạp lại cùng `batch_id = B1`, **Then** hệ thống trả kết quả `ALREADY_APPLIED`, số dư và số chứng từ không đổi.
  - *AC (Negative):* **Given** *batch* `B3` có dòng thứ 10.000 vi phạm validator, **When** nạp chính thức, **Then** toàn bộ *transaction* được `ROLLBACK`, số bản ghi sổ cái không đổi, và `audit_logs` ghi một sự kiện thất bại.
- **BR-MIG-011 (MUST) — Parallel run.** *Source: operational requirement (no legal text); `15-module-mig.md` §6, [ROADMAP.md](../ROADMAP.md) (Parallel Run `11/05/2027 – 25/06/2027`), [PILOT_SELECTION.md](../pilot/PILOT_SELECTION.md) §3–4.* Cửa sổ chạy song song **`11/05/2027 – 20/06/2027`**, *Go/No-Go Review* **`21/06/2027 – 25/06/2027`** (tổng `11/05 – 25/06`), trên các *pilot client* (3–5 *client companies*, §6). Điều kiện thoát = **4 gate** của PILOT_SELECTION §4: (1) *Tie-out* `0 VND` (kể cả VAT/PIT), (2) không còn lỗi P0/S1 mở, (3) `audit_logs` đầy đủ 100%, (4) *UAT* được *Chief Accountant* và Vincent ký. **MUST** có *Reconcile Differences Report* mỗi kỳ: kỳ, tài khoản/đối tượng, số cũ, số mới, chênh lệch, nguyên nhân (`TIMING` / `ROUNDING` / `CONFIG` / `DEFECT`), người phụ trách, trạng thái; đến `25/06/2027` không còn chênh lệch chưa giải thích. Chạy song song dùng **Rehearsal DB** (scratch) cho từng *client*; DB production chỉ nhận lần nạp chính thức tại Snapshot Date và **không bao giờ "thăng cấp" Rehearsal DB thành DB production** (**Locked `D16`, `2026-12-08`**).
  - *AC:* **Given** *pilot client* `C` kết thúc cửa sổ chạy song song, **When** *Go/No-Go Review* ngày `25/06/2027`, **Then** *Reconcile Differences Report* có `0` dòng trạng thái `UNEXPLAINED` và cả 4 gate đạt thì mới được phép *Go-live* cho `C`.
  - *AC (Negative):* **Given** `C` còn 1 dòng chênh lệch `UNEXPLAINED` hoặc 1 lỗi S1 mở, **When** đến `25/06/2027`, **Then** kết quả là *No-Go* cho `C` và `C` tiếp tục dùng phần mềm cũ (Rollback Plan §6).
- **BR-MIG-012 (MUST) — Cutover freeze, cut-off & phê duyệt nạp chính thức.** *Source: operational requirement (no legal text); `15-module-mig.md` §6 Cutover; [PILOT_SELECTION.md](../pilot/PILOT_SELECTION.md) §3 (`30/06/2027` freeze) & §4; mốc biên lai giấy `NĐ 254/2026 Điều 44.2` đã được tham chiếu tại §4 (không bổ sung nội dung pháp lý mới).* (a) Từ `30/06/2027` phần mềm cũ bị **đóng băng nhập liệu**; chụp *Snapshot* + *Backup* (SHA-256) trước khi nạp; (b) chứng từ có ngày `≤ 30/06/2027` phát hiện **sau** Snapshot **không** được hậu kiểm vào kỳ đã nạp/đã khóa; ghi vào **Late Cut-off Register**, nhập ở kỳ `2027-07` với **ngày chứng từ gốc được giữ nguyên** và cờ `late_cutoff`, *Chief Accountant* duyệt; biên lai giấy phát sinh sau mốc `31/12/2026` không được chấp nhận làm chứng từ nhập (chỉ biên lai điện tử, theo §4); (c) nạp chính thức cho từng *client* **MUST** được phê duyệt bằng *Go/No-Go* đã ký (**Firm Owner / Vincent + *Chief Accountant***, PILOT_SELECTION §4) và **người chạy nạp (System Admin / Tech) ≠ người phê duyệt** (`Maker != Checker`); `actor` do server xác định; **không nạp lại (*re-import*) sau khi kỳ `2027-07` đã có chứng từ phát sinh** — mọi chứng từ trễ sau mốc đó đi qua *Late Cut-off Register* ở kỳ `2027-07` (và khai `KHBS` nếu làm thay đổi tờ khai thuế), chỉ cho phép nạp lại khi `2027-07` chưa có bút toán (`Maker != Checker`, **Locked `D16`, `2026-12-08`**).
  - *AC:* **Given** hóa đơn ngày `2027-06-28` đến ngày `2027-07-03`, **When** kế toán nhập, **Then** chứng từ nằm ở kỳ `2027-07`, giữ ngày `2027-06-28`, gắn `late_cutoff = true`, xuất hiện trong *Late Cut-off Register* và cần *Chief Accountant* duyệt.
  - *AC (Negative):* **Given** người chạy *batch* chính thức cũng là người ký *Go/No-Go*, **When** thực hiện nạp, **Then** hệ thống chặn (`403 SOD_VIOLATION`) và ghi `audit_logs`.

---

## 8. Open Questions & Verified Baseline

- **Đã xác minh (`2026-12-07`):** **NĐ 254/2026 Điều 44.2** (chấm dứt biên lai giấy từ `01/01/2027`). *(Trích dẫn TT 99/2025 Điều 29.1 & Điều 30 cho `BR-MIG-003` không còn được dùng — `BR-MIG-003` đã đóng ngày `2026-12-08`.)*
- **Open Question:** Danh sách 3–5 *client companies* thí điểm cho giai đoạn *Parallel Run* (trước Go-live `01/07/2027`) là những công ty nào?
