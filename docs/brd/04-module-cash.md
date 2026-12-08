# Module CASH — Cash & Bank (Tiền mặt & Ngân hàng)

---

## 1. Objective, Scope, Out of Scope

- **Objective:** Quản lý toàn bộ dòng tiền mặt (VND/ngoại tệ) và tiền gửi ngân hàng của từng *client company*, kiểm soát chặt chẽ chứng từ thanh toán không dùng tiền mặt phục vụ khấu trừ VAT và chi phí được trừ CIT, ngăn chặn âm quỹ và đối chiếu sao kê ngân hàng.
- **In Scope:**
  - Phiếu thu (*Receipts*), Phiếu chi (*Payments*), Báo có (*Credit Advice*), Báo nợ (*Debit Advice*).
  - Tạm ứng & Thanh toán tạm ứng (*Advances & Settlement*).
  - Kiểm kê quỹ (*Cash Count*) & xử lý thừa/thiếu quỹ.
  - Nhiều tài khoản ngân hàng & đa tiền tệ (*Multi-account & Multi-currency Banking*).
  - Import sao kê ngân hàng & đối chiếu tự động (*Statement Import & Auto-matching*).
  - Quản lý khế ước vay & lãi vay (*Loans & Interest*).
  - Kiểm soát chứng từ thanh toán không dùng tiền mặt (*Non-cash Payment Evidence*) cho VAT và CIT từ **5,000,000 VND** (bao gồm cộng gộp cùng ngày/cùng nhà cung cấp) `[VERIFY: văn bản thuế GTGT & TNDN hiện hành]`.
  - Theo dõi thanh toán trả chậm (*Deferred Payment*) và bút toán điều chỉnh nếu sau đó thanh toán bằng tiền mặt.
  - Chặn âm quỹ (*Negative-cash Prevention*).
- **Out of Scope:**
  - Kết nối *Open Banking API* trực tiếp (do triển khai *on-premise*, internet hạn chế).
  - Quản lý đầu tư tài chính phức tạp (cổ phiếu, trái phiếu, phái sinh).

---

## 2. Actors, Permissions, Segregation of Duties

| Actor | Quyền chính trên Module CASH | Hạn chế / SoD |
|---|---|---|
| **Junior Data Entry** | Lập *Draft* Phiếu thu/chi, nhập sao kê ngân hàng, lập biên bản kiểm kê quỹ (*Draft*). | **Cấm** *Post*, *Void*, duyệt chi, tắt cảnh báo âm quỹ/thanh toán không dùng tiền mặt. |
| **Client-facing Accountant** | Lập & *Post* thu/chi trong hạn mức, đối chiếu sao kê, theo dõi tạm ứng & công nợ trả chậm. | Chỉ thao tác trên ~10 *clients* được giao. |
| **Chief Accountant** | Duyệt chi vượt hạn mức, duyệt xử lý thừa/thiếu quỹ, duyệt điều chỉnh VAT/CIT do trả chậm bằng tiền mặt, *Void* chứng từ. | Không tự xóa vật lý chứng từ; mọi *Void* ghi *Audit Log*. |
| **Client Director** | Xem số dư quỹ/ngân hàng, dòng tiền, đề nghị thanh toán. | Chỉ xem (*Read-only*) hoặc duyệt đề nghị chi (nếu cấu hình). |
| **Auditor / Tax Officer** | *Read-only* sổ quỹ, sổ tiền gửi, sao kê, chứng từ ngân hàng, log đối chiếu. | Không có quyền ghi/sửa. |

---

## 3. Process Flow (Mermaid)

```mermaid
flowchart LR
  subgraph Normal["Normal Path"]
    N1["Lập Thu/Chi hoặc Import Sao kê"] --> N2["Kiểm tra Tồn quỹ >= 0 & Ngưỡng 5tr"]
    N2 --> N3["Phê duyệt & Ghi sổ (Posted)"]
    N3 --> N4["Cập nhật Sổ quỹ / Sổ TGNH"]
  end
  subgraph Exception["Exception & Tax Control Path"]
    E1["Chi vượt tồn quỹ"] --> E2["Chặn Post (Negative Cash)"]
    E3["Hóa đơn >= 5tr (hoặc cộng gộp >= 5tr/ngày) trả tiền mặt"] --> E4["Cảnh báo / Đánh dấu VAT không khấu trừ & CIT không được trừ"]
  end
  subgraph Correction["Deferred Payment Adjustment"]
    C1["Trước đó ghi nhận công nợ trả chậm (đã khấu trừ VAT)"] --> C2["Thực tế trả bằng tiền mặt"]
    C2 --> C3["Tạo bút toán điều chỉnh giảm VAT khấu trừ & loại chi phí CIT"]
  end
  N2 --> E1
  N2 --> E3
  N3 --> C1
```

---

## 4. Master Data & Field List

| Entity | Field | Meaning | Mandatory | Validation | Legal Source |
|---|---|---|---|---|---|
| **Bank Account** | `bank_acc_no`, `bank_name`, `currency`, `gl_account` | Tài khoản ngân hàng & TK kế toán tương ứng | Yes | Không trùng `bank_acc_no` trong cùng *company* | TT 99/2025 `[VERIFY]`, TT 133/2016 `[VERIFY]` |
| **Cash / Bank Voucher** | `voucher_no`, `date`, `type`, `currency`, `fx_rate`, `amount_vnd`, `payment_method` | Chứng từ thu/chi, phương thức (Cash / Bank) | Yes | `amount_vnd > 0`; nếu Cash phải kiểm tra tồn quỹ | Luật KT 88/2015 `[VERIFY]` |
| **Advance** | `employee_id`, `advance_date`, `due_date`, `amount`, `settled_amount` | Theo dõi tạm ứng nhân viên | Yes | `settled_amount <= amount` (hoặc thu/chi bù trừ) | TT 99/2025 `[VERIFY]` |
| **Loan Contract** | `loan_no`, `lender`, `principal`, `interest_rate`, `term`, `is_related_party` | Khế ước vay & lãi suất | Yes (nếu vay) | `interest_rate >= 0`; gắn cờ *Related Party* nếu có | NĐ giao dịch liên kết `[VERIFY]` |

---

## 5. Business Rules & Calculations (Worked Examples in VND)

1. **Chặn âm quỹ (`BR-CASH-001`):** Tại mọi thời điểm ghi sổ (*Post*), `Tồn quỹ hiện tại - Số tiền chi >= 0` (theo từng quỹ tiền mặt & từng loại tiền tệ). Nếu `< 0`, hệ thống **chặn *Post*** (trừ khi *Chief Accountant* cấu hình cho phép *Overdraft* đối với tài khoản ngân hàng có hạn mức thấu chi).
2. **Ngưỡng thanh toán không dùng tiền mặt từ 5,000,000 VND (`BR-CASH-002`) — Verified (`NĐ 181/2025 Đ26`, `NĐ 320/2025`, `NĐ 144/2026 Đ4`):**
   - *Ví dụ 1 (Đơn lẻ):* Hóa đơn mua dịch vụ `6,600,000 VND` (gồm VAT 10% = `600,000 VND`). Nếu trả bằng **tiền mặt**: VAT `600,000 VND` **không được khấu trừ** (`NĐ 181/2025 Đ26`), và toàn bộ `6,600,000 VND` bị gắn cờ **chi phí không được trừ CIT** (`NĐ 320/2025`).
   - *Ví dụ 2 (Cộng gộp cùng ngày — `NĐ 320/2025`):* Trong ngày `2026-11-27`, công ty mua của Nhà cung cấp X 2 hóa đơn: `3,000,000 VND` và `2,500,000 VND` (tổng = `5,500,000 VND >= 5,000,000 VND`). Nếu trả tiền mặt, hệ thống tự động phát hiện tổng giá trị cùng ngày/cùng người bán vượt ngưỡng và gắn cờ chi phí không được trừ CIT.
3. **Thanh toán trả chậm & Điều chỉnh quá hạn (`BR-CASH-003` — `NĐ 144/2026/NĐ-CP Điều 4`):**
   - *Ví dụ:* Mua hàng trả chậm `≥ 5,000,000 VND` (VAT `1,000,000 VND`), được kê khai khấu trừ VAT khi chưa đến hạn thanh toán theo hợp đồng. Đến hạn thanh toán theo hợp đồng mà chưa có chứng từ không dùng tiền mặt, hệ thống yêu cầu kê khai điều chỉnh giảm VAT đầu vào (`1,000,000 VND`) tại kỳ phát sinh nghĩa vụ thanh toán; nếu sau đó có chứng từ không dùng tiền mặt thì được kê khai khấu trừ lại vào kỳ có chứng từ.
4. **Tính lãi vay (`BR-CASH-004`):** `Lãi vay kỳ = Dư nợ gốc × Lãi suất năm × (Số ngày thực tế / 365)` (hoặc 360 theo cấu hình hợp đồng).

---

## 6. Journal Entry Matrix (Circular 99/2025 vs. Circular 133/2016)

| Event | Debit | Credit | Amount Basis | VAT / CIT Effect | Source Document | TT 133/2016 Difference |
|---|---|---|---|---|---|---|
| **Thu tiền mặt / TGNH** | TK 111 / 112 `[VERIFY]` | TK 131 / 511 / 141... `[VERIFY]` | Số tiền thực thu (VND) | Không phát sinh thuế (trừ thu trực tiếp DT) | Phiếu thu / Báo có | Tương tự |
| **Chi trả nhà cung cấp (Chuyển khoản)** | TK 331 `[VERIFY]` | TK 112 `[VERIFY]` | Số tiền thực trả | Đủ điều kiện chứng từ không dùng tiền mặt | Ủy nhiệm chi / Báo nợ | Tương tự |
| **Điều chỉnh trả chậm bằng tiền mặt** | TK Chi phí / Nguyên giá (hoặc 632/642/811) `[VERIFY]` | TK 133 (VAT không được khấu trừ) `[VERIFY]` | Số VAT đã khấu trừ trước đó | Giảm VAT khấu trừ; loại chi phí CIT tương ứng | Phiếu kế toán điều chỉnh | Tương tự |
| **Chi tạm ứng nhân viên** | TK 141 `[VERIFY]` | TK 111 / 112 `[VERIFY]` | Số tiền tạm ứng | Chưa tính chi phí CIT đến khi hoàn ứng | Phiếu chi + Đề nghị tạm ứng | Tương tự |

---

## 7. Tax Impact & Return Mapping

- **VAT:** Hóa đơn $\ge 5,000,000$ VND (hoặc cộng gộp cùng ngày $\ge 5,000,000$ VND) thiếu chứng từ thanh toán không dùng tiền mặt sẽ bị loại khỏi chỉ tiêu *Thuế GTGT được khấu trừ* trên tờ khai VAT `[VERIFY]`.
- **CIT:** Gắn cờ *Chi phí không được trừ* cho các khoản chi tiền mặt vượt ngưỡng hoặc lãi vay vượt trần (nếu có giao dịch liên kết / chưa góp đủ vốn điều lệ) `[VERIFY]`.

---

## 8. Vouchers, Ledgers, Reports & Printed Forms

- **Vouchers:** Phiếu thu, Phiếu chi, Giấy báo Có, Giấy báo Nợ, Giấy đề nghị tạm ứng, Bảng thanh toán tạm ứng, Biên bản kiểm kê quỹ.
- **Ledgers & Reports:** Sổ quỹ tiền mặt (VND & ngoại tệ), Sổ tiền gửi ngân hàng (theo từng tài khoản), Báo cáo tồn quỹ theo ngày, Báo cáo tuổi tạm ứng, Bảng đối chiếu sao kê ngân hàng, Báo cáo cảnh báo hóa đơn $\ge 5$ triệu chưa có chứng từ ngân hàng.

---

## 9. Integrations & Import/Export

- **Import:** Import sao kê ngân hàng (Excel/CSV theo mẫu chuẩn các ngân hàng phổ biến tại VN) → Tự động khớp (*Auto-matching*) theo số tiền, ngày, nội dung/số hóa đơn với chứng từ trên sổ.
- **Export:** Xuất Sổ quỹ, Sổ TGNH, Biên bản kiểm kê quỹ ra Excel/PDF.

---

## 10. Controls, Audit Trail, Period-Lock Behaviour

- **Negative Cash Prevention:** Kiểm tra tồn quỹ tại thời điểm *Post*; chặn tuyệt đối nếu âm quỹ.
- **Audit Trail:** Lưu vết mọi thao tác thu/chi, *Void*, điều chỉnh kiểm kê quỹ, *Auto-match* sao kê.
- **Period-Lock:** Kỳ đã khóa không cho phép lập/sửa/hủy Phiếu thu, Phiếu chi, Báo có, Báo nợ.

---

## 11. Requirements & Acceptance Criteria

- **BR-CASH-001 (MUST):** Hệ thống **MUST** chặn ghi sổ (*Post*) Phiếu chi tiền mặt nếu làm số dư quỹ tại ngày chứng từ `< 0`.
  - *AC (Negative):* **Given** tồn quỹ tiền mặt VND ngày `2026-11-27` là `3,000,000 VND`, **When** kế toán *Post* Phiếu chi `3,500,000 VND` cùng ngày, **Then** hệ thống từ chối (`NEGATIVE_CASH_BALANCE`) và không ghi sổ.
- **BR-CASH-002 (MUST):** Hệ thống **MUST** kiểm tra ngưỡng thanh toán không dùng tiền mặt `5,000,000 VND` (`NĐ 181/2025 Đ26`, `NĐ 320/2025`) gồm cả đơn lẻ, cộng gộp cùng ngày/cùng người bán, và cảnh báo điều chỉnh giảm VAT khi hợp đồng trả chậm quá hạn (`NĐ 144/2026 Đ4`).
  - *AC (Boundary):* **Given** 2 hóa đơn cùng NCC ngày `2026-11-27` trị giá `2,500,000 VND` và `2,500,000 VND` (tổng = `5,000,000 VND`), **When** kế toán chọn thanh toán bằng tiền mặt, **Then** hệ thống cảnh báo vượt ngưỡng và đánh dấu VAT không đủ điều kiện khấu trừ.
  - *Related BRs:* ↔ `BR-COMP-006`, `BR-COMP-007`. **Authoritative for implementation & tests: `BR-CASH-002`** (`≥ 5M VND` non-cash payment check & same-day same-vendor aggregation).
- **BR-CASH-003 (MUST):** Hệ thống **MUST** hỗ trợ import sao kê ngân hàng và gợi ý đối chiếu tự động theo số tiền & ngày giao dịch.
  - *AC:* **Given** file sao kê có dòng chi `11,000,000 VND` ngày `2026-11-25`, **When** import vào hệ thống, **Then** hệ thống tự động khớp với Ủy nhiệm chi `11,000,000 VND` ngày `2026-11-25` đang chờ đối chiếu.

---

## 12. Open Questions & Verified Baseline

- **Đã xác minh (`2026-12-07`):** Ngưỡng `05 triệu đồng` tại **NĐ 181/2025/NĐ-CP Điều 26** (VAT), **NĐ 320/2025/NĐ-CP** (CIT — gồm cộng gộp cùng ngày), và **NĐ 144/2026/NĐ-CP Điều 4** (trả chậm quá hạn hợp đồng); trần lãi vay **30% EBITDA** (chuyển tối đa 05 năm) tại **NĐ 255/2026/NĐ-CP**.
- **Open Question:** Tài khoản ngân hàng có hạn mức thấu chi (*Overdraft*) có được phép cấu hình cho phép số dư âm đến hạn mức đó không?
