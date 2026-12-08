# Module PAY — Payroll, Insurance & PIT (Tiền lương, Bảo hiểm & Thuế TNCN)

---

## 1. Objective, Scope, Out of Scope

- **Objective:** Tự động hóa tính lương (*Gross-to-Net* & *Net-to-Gross*), trích đóng BHXH/BHYT/BHTN/KPCĐ theo *date-effective* tỷ lệ và mức trần, tính & quyết toán Thuế TNCN (cư trú & không cư trú), phân bổ chi phí lương sang Sổ cái, xuất file chi lương ngân hàng và bảo vệ tuyệt đối dữ liệu cá nhân của người lao động.
- **In Scope:**
  - Hợp đồng lao động (*Contracts*: chính thức, thử việc, thời vụ/dịch vụ).
  - Import bảng chấm công (*Timekeeping Import*).
  - Tính lương *Gross-to-Net* & *Net-to-Gross*.
  - Đóng góp Bảo hiểm & Công đoàn (*Insurance & Union Contributions*) với tỷ lệ & mức trần *date-effective* `[VERIFY]`.
  - Thuế TNCN cá nhân cư trú & không cư trú (*Resident & Non-resident PIT*), Người phụ thuộc (*Dependants*), Thu nhập miễn thuế (*Exempt Income*).
  - Quyết toán thuế TNCN & Chứng từ khấu trừ thuế TNCN (*PIT Finalisation & Withholding Documents*).
  - Bút toán hạch toán/trích trước lương (*Accrual Journals*), Phân bổ chi phí lương (*Cost Allocation*), File thanh toán ngân hàng (*Bank Payment File*).
  - Tối thiểu hóa & Mã hóa dữ liệu cá nhân (*Minimisation & Encryption of Personal Data* theo văn bản PDP hiện hành `[VERIFY]`).
- **Out of Scope:**
  - Chấm công trực tiếp trên máy chấm công / GPS (chỉ import kết quả chấm công).
  - Cổng nhân viên tự tra cứu phiếu lương (*Employee Self-Service Portal* — để giai đoạn sau do triển khai *on-premise* nội bộ).

---

## 2. Actors, Permissions, Segregation of Duties

| Actor | Quyền chính trên Module PAY | Hạn chế / SoD |
|---|---|---|
| **Junior Data Entry** | Nhập thông tin hợp đồng, người phụ thuộc (*Draft*), import bảng chấm công. | **Cấm** xem bảng lương tổng hợp nhạy cảm (nếu phân quyền), **cấm** *Post* bút toán lương hoặc xuất file chi lương. |
| **Client-facing Accountant** | Chạy tính lương, kiểm tra BHXH/PIT, lập tờ khai PIT & *Post* bút toán lương cho ~10 *clients* được giao. | Chỉ truy cập dữ liệu nhân sự của đúng *clients* được phân công. |
| **Chief Accountant** | Phê duyệt bảng lương chính thức, duyệt file chi lương ngân hàng, duyệt quyết toán PIT năm & chứng từ khấu trừ PIT. | Mọi chỉnh sửa bảng lương sau khi duyệt phải ghi *Audit Log*. |
| **Client Director** | Duyệt bảng lương tổng hợp & ký lệnh chi lương. | *Read-only* trên sổ sách kế toán. |
| **System Admin** | Quản trị mã hóa dữ liệu cá nhân, *backup/restore*. | **Cấm** xem chi tiết thu nhập/CCCD nhân viên (*Least Privilege*). |

---

## 3. Process Flow (Mermaid)

```mermaid
flowchart LR
  subgraph Normal["Normal Path (Monthly Payroll)"]
    N1["Hợp đồng & Người phụ thuộc"] --> N2["Import Bảng chấm công"]
    N2 --> N3["Tính Gross-to-Net, BHXH, PIT (Date-effective)"]
    N3 --> N4["Chief Accountant / Client Director duyệt"]
    N4 --> N5["Post GL & Xuất Bank Payment File"]
  end
  subgraph Exception["Exception & Correction"]
    E1["Sai sót chấm công / Truy lĩnh / Truy thu"] --> E2["Lập bảng điều chỉnh kỳ hiện tại (không sửa kỳ đã khóa)"]
  end
  subgraph YearEnd["Year-End PIT Finalisation"]
    Y1["Tổng hợp thu nhập cả năm & Ủy quyền quyết toán"] --> Y2["Tính PIT quyết toán / Cấp chứng từ khấu trừ"]
  end
  N4 --> E1
  N5 --> Y1
```

---

## 4. Master Data & Field List

| Entity | Field | Meaning | Mandatory | Validation | Legal Source |
|---|---|---|---|---|---|
| **Employee** | `emp_id`, `full_name`, `tax_code`, `id_card_encrypted`, `is_resident`, `bank_acc` | Hồ sơ nhân viên (mã hóa CCCD/TK ngân hàng) | Yes | Masking khi hiển thị; chỉ *authorized role* giải mã | Luật PDP hiện hành `[VERIFY]` |
| **Contract** | `contract_type`, `gross_or_net`, `base_salary`, `allowances`, `start_date`, `end_date` | Loại HĐ, lương Gross/Net, phụ cấp | Yes | `base_salary >= lương tối thiểu vùng` `[VERIFY]` | Bộ luật Lao động `[VERIFY]` |
| **Dependant** | `dep_name`, `dep_tax_code`, `effective_from`, `effective_to` | Người phụ thuộc giảm trừ gia cảnh | Conditional | Không trùng thời gian giảm trừ ở nhiều nơi | Luật Thuế TNCN `[VERIFY]` |
| **Rate & Cap Config** | `effective_from`, `bhxh_emp`, `bhxh_comp`, `bhyt`, `bhtn`, `kpcd`, `salary_cap`, `personal_deduction`, `dep_deduction`, `pit_brackets` | Cấu hình *date-effective* tỷ lệ BH, mức trần, giảm trừ, biểu thuế | Yes | Không *hard-code*; chọn theo ngày chi trả/kỳ lương | Luật BHXH `[VERIFY]`, Luật PIT `[VERIFY]` |

---

## 5. Business Rules & Calculations (Worked Examples: 15M, 40M, 120M VND Gross)

> **Lưu ý (`<legal_rules>` #2 & #4):** Mọi tỷ lệ BHXH/BHYT/BHTN, mức trần đóng BH (**20 lần mức tham chiếu** theo **Luật BHXH 41/2024/QH15 Điều 31.1.đ**, hạn đóng ngày cuối tháng tiếp theo theo **Điều 34.4**, chậm/trốn đóng nộp **0,03%/ngày** theo **Điều 40–41**), mức giảm trừ gia cảnh (**15,5 triệu/tháng** bản thân; **6,2 triệu/tháng** mỗi người phụ thuộc theo **Luật Thuế TNCN 109/2025/QH15 Điều 10.1**) và biểu thuế lũy tiến **5 bậc (5%/10%/20%/30%/35%)** (**Luật 109/2025 Điều 9**), ngưỡng thu nhập người phụ thuộc `≤ 3,000,000 VND/tháng` (**TT 87/2026/TT-BTC Điều 3.1**) và ngưỡng khấu trừ vãng lai `10%` từ `≥ 5,000,000 VND/lần` (**NĐ 253/2026/NĐ-CP Điều 50.2**, hiệu lực `01/07/2026`, áp dụng kỳ tính thuế 2026) đều là **date-effective configuration**. Dưới đây là **công thức chuẩn** và **ví dụ minh họa cấu trúc tính toán** cho 3 mức lương Gross (**15,000,000**, **40,000,000**, **120,000,000 VND**) với giả định: cá nhân cư trú, hợp đồng chính thức, không có thu nhập miễn thuế, 0 người phụ thuộc, các tham số `R_emp` (tỷ lệ BH NLĐ), `Cap_BH` (`20× mức tham chiếu`), `D_self` (`15,500,000 VND`), `Tax(TI)` (biểu thuế 5 bậc) lấy từ bảng cấu hình hiệu lực tại kỳ lương:

- **Công thức chung:**
  1. `Lương đóng BH = min(Gross, Cap_BH)`
  2. `BH_NLĐ = Lương đóng BH × R_emp`
  3. `Thu nhập chịu thuế (TNCT) = Gross - Thu nhập miễn thuế`
  4. `Thu nhập tính thuế (TI) = max(0, TNCT - BH_NLĐ - D_self - (Số_NPT × D_dep))`
  5. `PIT = Tax_Progressive(TI)`
  6. `Net = Gross - BH_NLĐ - PIT`

| Chỉ tiêu | Case 1: Gross 15,000,000 VND | Case 2: Gross 40,000,000 VND | Case 3: Gross 120,000,000 VND | Ghi chú |
|---|---|---|---|---|
| **1. Gross Salary** | `15,000,000` | `40,000,000` | `120,000,000` | Tổng thu nhập theo HĐLĐ |
| **2. Lương đóng BH** | `min(15,000,000, Cap_BH)` | `min(40,000,000, Cap_BH)` | `Cap_BH` (bị chặn trần) | `[VERIFY: Cap_BH theo lương cơ sở/tối thiểu vùng]` |
| **3. BHXH/BHYT/BHTN (NLĐ)** | `Lương đóng BH × R_emp` | `Lương đóng BH × R_emp` | `Cap_BH × R_emp` | `[VERIFY: R_emp]` |
| **4. Giảm trừ bản thân** | `D_self` | `D_self` | `D_self` | `[VERIFY: D_self]` |
| **5. Thu nhập tính thuế (TI)** | `max(0, 15,000,000 - BH - D_self)` | `40,000,000 - BH - D_self` | `120,000,000 - BH - D_self` | Nếu $\le 0$ thì PIT = 0 |
| **6. Thuế TNCN (PIT)** | `Tax(TI)` (bậc thấp) | `Tax(TI)` (bậc trung) | `Tax(TI)` (chạm bậc cao nhất) | `[VERIFY: Biểu thuế lũy tiến]` |
| **7. Net Salary** | `15,000,000 - BH - PIT` | `40,000,000 - BH - PIT` | `120,000,000 - BH - PIT` | Số tiền thực lĩnh chuyển khoản |

- **Net-to-Gross:** Hệ thống giải phương trình ngược (bằng thuật toán tìm kiếm nhị phân trên `Decimal`) từ `Net` mục tiêu để tìm `Gross` chính xác đến 1 VND.

---

## 6. Journal Entry Matrix (Circular 99/2025 vs. Circular 133/2016)

| Event | Debit | Credit | Amount Basis | VAT / CIT Effect | Source Document | TT 133/2016 Difference |
|---|---|---|---|---|---|---|
| **Hạch toán lương & BH công ty đóng** | TK 641 / 642 / 622 `[VERIFY]` | TK 334 (Lương)<br>TK 338 (BH công ty) `[VERIFY]` | Tổng Gross + BH phần DN đóng | Được trừ CIT nếu có HĐLĐ, chứng từ chi & đóng đủ BH `[VERIFY]` | Bảng lương đã duyệt | TT 133 dùng TK 642 / 154 `[VERIFY]` |
| **Khấu trừ BH & PIT phần NLĐ** | TK 334 `[VERIFY]` | TK 338 (BH NLĐ)<br>TK 3335 (PIT) `[VERIFY]` | BH NLĐ + PIT khấu trừ | Nghĩa vụ nộp NSNN & CQ BHXH | Bảng tính lương & PIT | Tương tự |
| **Chi trả lương qua ngân hàng** | TK 334 `[VERIFY]` | TK 112 `[VERIFY]` | Tổng Net thực trả | Đủ điều kiện chứng từ chi trả không dùng tiền mặt | Ủy nhiệm chi / Bank Payment File | Tương tự |

---

## 7. Tax Impact & Return Mapping

- **PIT:** Tự động tổng hợp số liệu lên Tờ khai khấu trừ PIT (tháng/quý) và Tờ khai quyết toán PIT năm (bao gồm danh sách ủy quyền quyết toán và thu nhập vãng lai) `[VERIFY: mẫu tờ khai PIT hiện hành]`.
- **CIT:** Chi phí lương trích trước nhưng đến hạn nộp hồ sơ quyết toán CIT năm chưa thực chi sẽ bị gắn cờ **Chênh lệch tạm thời** (loại khỏi chi phí được trừ năm hiện tại) `[VERIFY]`.

---

## 8. Vouchers, Ledgers, Reports & Printed Forms

- **Vouchers:** Bảng chấm công, Bảng thanh toán tiền lương, Phiếu lương (Payslip), Chứng từ khấu trừ thuế TNCN điện tử.
- **Ledgers & Reports:** Sổ chi tiết TK 334, TK 338, TK 3335; Bảng tổng hợp trích nộp BHXH/BHYT/BHTN/KPCĐ; Bảng kê quyết toán PIT.

---

## 9. Integrations & Import/Export

- **Import:** Import bảng chấm công từ Excel/CSV; import danh sách nhân viên & người phụ thuộc.
- **Export:** Xuất **Bank Payment File** (định dạng Excel/CSV theo chuẩn từng ngân hàng để *upload* chi lương hàng loạt); xuất file XML/Excel tờ khai PIT & BHXH.

---

## 10. Controls, Audit Trail, Period-Lock Behaviour

- **Personal Data Protection:** Mã hóa CCCD, số tài khoản ngân hàng, mức lương; che (*masking*) thông tin nhạy cảm với vai trò không có thẩm quyền; ghi *Audit Log* mọi thao tác xem/xuất bảng lương.
- **Period-Lock:** Kỳ đã khóa chặn sửa bảng chấm công, bảng lương, bút toán lương trong kỳ đó.

---

## 11. Requirements & Acceptance Criteria

- **BR-PAY-001 (MUST):** Hệ thống **MUST** sử dụng *date-effective configuration* cho tỷ lệ BHXH/BHYT/BHTN/KPCĐ, mức trần đóng BH, giảm trừ gia cảnh, ngưỡng thu nhập người phụ thuộc (`≤ 3,000,000 VND/tháng` theo **TT 87/2026 Đ3.1**), ngưỡng khấu trừ vãng lai `10%` (`≥ 5,000,000 VND/lần` theo **NĐ 253/2026 Đ50.2**) và biểu thuế PIT.
  - *AC:* **Given** mức trần đóng BH thay đổi từ ngày `01/07/2027`, **When** tính lương tháng `06/2027` và `07/2027`, **Then** tháng 06 dùng mức trần cũ và tháng 07 dùng mức trần mới tự động.
- **BR-PAY-002 (MUST):** Hệ thống **MUST** mã hóa dữ liệu cá nhân nhạy cảm (CCCD, tài khoản ngân hàng) và chỉ cho phép *Authorized Roles* của đúng *client company* truy cập.
  - *AC (Negative):* **Given** *System Admin* hoặc nhân viên không được gán *client* A, **When** truy vấn bảng lương *client* A, **Then** hệ thống từ chối (`403 Forbidden`).

---

## 12. Open Questions & `[VERIFY]` Items

- **Đã xác minh (`2026-12-08`):** **NĐ 253/2026/NĐ-CP** (Đ47 người phụ thuộc, Đ50.2 khấu trừ `10%` từ `≥ 5,000,000 VND/lần`, Đ69.1–2 hiệu lực `01/07/2026` & thay thế `NĐ 65/2013`); **TT 87/2026/TT-BTC Đ3.1** (ngưỡng thu nhập người phụ thuộc `≤ 3,000,000 VND/tháng`); **Luật Thuế TNCN 109/2025/QH15** (Điều 9, 10); **Luật BHXH 41/2024/QH15** (Điều 31.1.đ, 32–34, 40–41); **Luật Việc làm 74/2025** & **NĐ 374/2025**; **NĐ 293/2025**; **NĐ 254/2026 Đ22–29**; **NĐ 356/2025**.
- **Đã xác minh (`2026-12-07`):** *(hợp nhất lên mục trên; giữ `Luật BHYT 25/2008` base text chưa đính kèm trực tiếp, dùng `Luật 46/2014` & `Luật 51/2024`).*
- **Open Question:** Công ty dịch vụ kế toán có trực tiếp phát hành chứng từ khấu trừ PIT điện tử cho nhân viên của *client* không, hay chỉ xuất bảng tính để *client* tự phát hành?
