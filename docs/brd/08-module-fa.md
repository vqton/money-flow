# Module FA — Fixed Assets, Tools & Prepaid Expenses (TSCĐ, CCDC & Chi phí trả trước)

---

## 1. Objective, Scope, Out of Scope

- **Objective:** Quản lý vòng đời Tài sản cố định (TSCĐ hữu hình, vô hình, thuê tài chính, BĐS đầu tư), Công cụ dụng cụ (CCDC) và Chi phí trả trước; theo dõi song song **Khấu hao Kế toán** và **Khấu hao Thuế** để tự động xác định chênh lệch tạm thời/vĩnh viễn khi quyết toán CIT.
- **In Scope:**
  - Ghi tăng/Mua sắm TSCĐ (*Acquisition*), Xây dựng cơ bản dở dang (*Construction in Progress - CIP*).
  - Tiêu chuẩn ghi nhận TSCĐ (*Capitalisation Criteria* `[VERIFY: ngưỡng nguyên giá theo Thông tư khấu hao hiện hành]`).
  - Thời gian sử dụng & Giới hạn khấu hao: **Kế toán vs. Thuế** (*Accounting vs. Tax Useful Life & Depreciable Limits*).
  - Phương pháp khấu hao (*Methods*: Đường thẳng, Số dư giảm dần có điều chỉnh, Theo số lượng/khối lượng sản phẩm).
  - Nâng cấp (*Upgrade*), Đánh giá lại (*Revaluation*), Thanh lý/Nhượng bán (*Disposal*).
  - Tài sản thuê tài chính & thuê hoạt động (*Leased Assets*), Bất động sản đầu tư (*Investment Property*), Tài sản sinh học (*Biological Assets* — nếu phát sinh).
  - Phân bổ Công cụ dụng cụ (CCDC) & Chi phí trả trước (*Tools & Prepaid Expense Allocation*).
  - Kiểm kê tài sản (*Asset Count*).
- **Out of Scope:**
  - Quản lý bảo trì, sửa chữa thiết bị chi tiết theo giờ máy (*CMMS*).

---

## 2. Actors, Permissions, Segregation of Duties

| Actor | Quyền chính trên Module FA | Hạn chế / SoD |
|---|---|---|
| **Junior Data Entry** | Lập *Draft* thẻ TSCĐ/CCDC, nhập biên bản bàn giao, nhập kết quả kiểm kê tài sản. | **Cấm** *Post* ghi tăng, chạy khấu hao hàng tháng, thanh lý hoặc đánh giá lại tài sản. |
| **Client-facing Accountant** | *Post* ghi tăng/giảm, chạy khấu hao & phân bổ CCDC hàng tháng, đối chiếu sổ TSCĐ với GL cho ~10 *clients*. | Không tự ý thay đổi khung thời gian khấu hao thuế vượt quy định. |
| **Chief Accountant** | Duyệt tiêu chuẩn vốn hóa, duyệt nâng cấp/đánh giá lại/thanh lý TSCĐ, duyệt chênh lệch khấu hao Kế toán vs. Thuế. | Mọi thay đổi phương pháp/thời gian khấu hao ghi *Audit Log*. |
| **Client Director** | Xem danh mục tài sản, giá trị còn lại, lịch khấu hao (*Management View*). | *Read-only*. |
| **Auditor / Tax Officer** | *Read-only* thẻ TSCĐ, bảng tính khấu hao, quyết định phương pháp khấu hao, biên bản kiểm kê & thanh lý. | Không có quyền ghi/sửa. |

---

## 3. Process Flow (Mermaid)

```mermaid
flowchart LR
  subgraph Normal["Normal Path (Acquisition to Depreciation)"]
    N1["Mua sắm / Hoàn thành XDCB"] --> N2["Kiểm tra Capitalisation Criteria"]
    N2 -- "Đạt chuẩn TSCĐ" --> N3["Ghi tăng TSCĐ (Accounting & Tax Life)"]
    N2 -- "Không đạt" --> N4["Ghi nhận CCDC / Chi phí trả trước (242)"]
    N3 --> N5["Chạy Khấu hao hàng tháng & Đẩy GL"]
  end
  subgraph Exception["Exception & Tax Limit"]
    E1["Thời gian KH Kế toán != Khung Thuế / Vượt trần"] --> E2["Tự động tách Chênh lệch tạm thời / vĩnh viễn CIT"]
  end
  subgraph Lifecycle["Upgrade, Revaluation & Disposal"]
    L1["Nâng cấp / Đánh giá lại / Thanh lý"] --> L2["Chief Accountant duyệt"]
    L2 --> L3["Cập nhật Nguyên giá / Ngừng khấu hao & Ghi nhận Lãi/Lỗ thanh lý"]
  end
  N3 --> E1
  N5 --> L1
```

---

## 4. Master Data & Field List

| Entity | Field | Meaning | Mandatory | Validation | Legal Source |
|---|---|---|---|---|---|
| **Fixed Asset** | `asset_code`, `name`, `asset_type`, `original_cost`, `put_in_use_date` | Mã, tên, loại (Hữu hình/Vô hình/Thuê TC/BĐSĐT), nguyên giá, ngày sử dụng | Yes | `original_cost >= ngưỡng vốn hóa` `[VERIFY]` | Thông tư khấu hao TSCĐ `[VERIFY]` |
| **Depreciation Profile** | `acct_life_months`, `tax_life_months`, `depreciation_method`, `tax_cap_amount` | Thời gian KH kế toán vs. thuế, phương pháp, mức trần tính thuế | Yes | `tax_life_months` nằm trong khung quy định `[VERIFY]` | Thông tư khấu hao `[VERIFY]`, Luật CIT `[VERIFY]` |
| **Tool / Prepaid** | `tool_code`, `total_amount`, `allocation_months`, `remaining_amount` | CCDC / Chi phí trả trước phân bổ nhiều kỳ | Yes | `allocation_months <= 36` (hoặc theo quy định hiện hành `[VERIFY]`) | TT 99/2025 `[VERIFY]`, Luật CIT `[VERIFY]` |

---

## 5. Business Rules & Calculations (Worked Examples in VND)

1. **Khấu hao Đường thẳng — Tách bạch Kế toán vs. Thuế (`BR-FA-001`):**
   - *Ví dụ:* Mua máy móc nguyên giá `120,000,000 VND`. Kế toán trích khấu hao theo ước tính sử dụng **4 năm (48 tháng)** → Khấu hao kế toán = `120,000,000 / 48 = 2,500,000 VND/tháng`. Khung tối thiểu của Thuế là **5 năm (60 tháng)** `[VERIFY]` → Khấu hao thuế tối đa = `120,000,000 / 60 = 2,000,000 VND/tháng`.
   - *Chênh lệch:* Phần vượt `500,000 VND/tháng` (`6,000,000 VND/năm`) được hệ thống tự động ghi nhận là **Chênh lệch tạm thời được khấu trừ** khi tính CIT (sẽ hoàn nhập ở năm thứ 5).
2. **Giới hạn nguyên giá tính khấu hao (Ô tô chở người từ 9 chỗ ngồi trở xuống không kinh doanh vận tải/du lịch/khách sạn) (`BR-FA-002` — `NĐ 320/2025/NĐ-CP`):**
   - Mức trần nguyên giá được trừ CIT là **1,6 tỷ đồng/xe**. Nếu nguyên giá `2,000,000,000 VND`, phần vượt `400,000,000 VND` bị gắn cờ **Chênh lệch vĩnh viễn** (không được trừ CIT suốt vòng đời tài sản).
3. **Nâng cấp TSCĐ (`BR-FA-003`):** Cộng thêm chi phí nâng cấp vào nguyên giá và tính lại mức khấu hao cho thời gian còn lại.
4. **Phân bổ CCDC (`BR-FA-004`):** Phân bổ đều từ tháng đưa vào sử dụng; giá trị còn lại khi báo hỏng được ghi nhận một lần vào chi phí trong kỳ.

---

## 6. Journal Entry Matrix (Circular 99/2025 vs. Circular 133/2016)

| Event | Debit | Credit | Amount Basis | VAT / CIT Effect | Source Document | TT 133/2016 Difference |
|---|---|---|---|---|---|---|
| **Ghi tăng TSCĐ mua mới** | TK 211 / 213 `[VERIFY]`<br>TK 133 `[VERIFY]` | TK 331 / 112 `[VERIFY]` | Nguyên giá + VAT | VAT khấu trừ nếu đủ ĐK thanh toán không dùng tiền mặt | Hóa đơn + Biên bản bàn giao | Tương tự |
| **Trích khấu hao TSCĐ hàng tháng** | TK 641 / 642 / 627 `[VERIFY]` | TK 214 `[VERIFY]` | Mức khấu hao kế toán tháng | Tách phần vượt khung thuế/vượt trần để điều chỉnh CIT | Bảng tính khấu hao TSCĐ | TT 133 dùng nhóm TK 642/154 `[VERIFY]` |
| **Thanh lý / Nhượng bán TSCĐ** | TK 214 (Hao mòn)<br>TK 811 (GTCL) `[VERIFY]` | TK 211 (Nguyên giá) `[VERIFY]` | Nguyên giá & Hao mòn lũy kế | Ghi nhận thu nhập khác (711) & VAT đầu ra theo hóa đơn thanh lý | Quyết định thanh lý + Hóa đơn bán | Tương tự |
| **Phân bổ CCDC / Chi phí trả trước** | TK 641 / 642 `[VERIFY]` | TK 242 `[VERIFY]` | `Giá trị / Số tháng phân bổ` | Được trừ CIT nếu đủ hóa đơn, đúng kỳ | Bảng phân bổ CCDC/242 | Tương tự |

---

## 7. Tax Impact & Return Mapping

- **VAT:** Tài sản phục vụ SXKD chịu VAT được khấu trừ toàn bộ VAT đầu vào (lưu ý giới hạn khấu trừ VAT đối với phần vượt trần của xe ô tô dưới 9 chỗ nếu có `[VERIFY]`).
- **CIT:** Bảng tổng hợp chênh lệch khấu hao (Kế toán vs. Thuế) tự động đổ số liệu điều chỉnh tăng/giảm lợi nhuận trước thuế trên Tờ khai quyết toán CIT.

---

## 8. Vouchers, Ledgers, Reports & Printed Forms

- **Vouchers:** Biên bản giao nhận TSCĐ, Thẻ TSCĐ, Biên bản đánh giá lại, Biên bản thanh lý TSCĐ, Biên bản kiểm kê TSCĐ/CCDC.
- **Ledgers & Reports:** Sổ TSCĐ, Sổ theo dõi CCDC, Bảng tính & phân bổ khấu hao TSCĐ hàng tháng, Bảng phân bổ chi phí trả trước, Báo cáo đối chiếu Khấu hao Kế toán vs. Khấu hao Thuế.

---

## 9. Integrations & Import/Export

- **Import:** Import danh sách TSCĐ, CCDC, giá trị còn lại đầu kỳ từ Excel (khi chuyển đổi từ MISA/Fast/Bravo).
- **Export:** Xuất Bảng tính khấu hao, Sổ TSCĐ, Thẻ TSCĐ ra Excel/PDF.

---

## 10. Controls, Audit Trail, Period-Lock Behaviour

- **Consistency Control:** Cấm thay đổi phương pháp khấu hao giữa năm tài chính.
- **Idempotency:** Chạy khấu hao tháng chỉ thực hiện 1 lần cho mỗi kỳ (nếu chạy lại phải *Void/Reverse* bút toán khấu hao cũ của kỳ mở đó).
- **Period-Lock:** Kỳ đã khóa chặn mọi thao tác ghi tăng/giảm, khấu hao, phân bổ CCDC trong kỳ đó.

---

## 11. Requirements & Acceptance Criteria

- **BR-FA-001 (MUST):** Hệ thống **MUST** cho phép theo dõi song song *Thời gian khấu hao Kế toán* và *Thời gian khấu hao Thuế* trên cùng một thẻ TSCĐ và tự động tính chênh lệch tạm thời.
  - *AC:* **Given** TSCĐ nguyên giá `120,000,000 VND`, KH kế toán 48 tháng (`2,500,000/tháng`), KH thuế 60 tháng (`2,000,000/tháng`), **When** chạy khấu hao tháng 1, **Then** GL ghi nhận `2,500,000 VND` và báo cáo thuế ghi nhận chênh lệch tạm thời `500,000 VND`.
- **BR-FA-002 (MUST):** Hệ thống **MUST** chặn chạy khấu hao cho kỳ đã khóa (*Period Lock*) hoặc chạy trùng 2 lần cho cùng 1 kỳ.
  - *AC (Negative):* **Given** kỳ `2026-10` đã chạy khấu hao và đã khóa sổ, **When** người dùng bấm chạy khấu hao lại cho `2026-10`, **Then** hệ thống từ chối (`PERIOD_CLOSED`).

---

## 12. Open Questions & Verified Baseline

- **Đã xác minh (`2026-12-07`):** **Thông tư 45/2013/TT-BTC** (Điều 3.1 ngưỡng vốn hóa `30,000,000 VND` & `> 1 năm`, Điều 9 các trường hợp không trích khấu hao, Điều 10 & Phụ lục 1 khung thời gian khấu hao); **NĐ 320/2025/NĐ-CP** (trần nguyên giá `1,6 tỷ đồng/xe` ô tô từ 9 chỗ ngồi trở xuống); **TT 99/2025/TT-BTC** & **TT 133/2016/TT-BTC** (tài sản sinh học & thuê tài chính).
- **Open Question:** *Client companies* có phát sinh **Bất động sản đầu tư** hoặc **Tài sản sinh học** trong giai đoạn Go-live không, hay đưa vào cấu hình mở rộng?
