# Module AP — Accounts Payable & Purchasing (Mua hàng & Công nợ phải trả)

---

## 1. Objective, Scope, Out of Scope

- **Objective:** Chuẩn hóa quy trình mua hàng (*Procure-to-Pay*), tiếp nhận và kiểm tra hóa đơn điện tử đầu vào (XML), đối chiếu 3 chiều, tính giá nhập kho (bao gồm *landed cost* và thuế nhập khẩu), xử lý thuế nhà thầu (FCT), bảng kê mua hàng không hóa đơn và quản lý công nợ phải trả chính xác theo chuẩn kế toán & thuế.
- **In Scope:**
  - Đơn mua hàng (*Purchase Order - PO*), Phiếu nhập kho (*Goods Receipt - GR*).
  - Tiếp nhận hóa đơn điện tử đầu vào từ file **XML**; kiểm tra (*Validation*): chữ ký số, trạng thái người bán `[VERIFY]`, trùng lặp hóa đơn, toán học (`Số lượng × Đơn giá`, tiền thuế, tổng thanh toán).
  - Đối chiếu 3 chiều (*Three-way match*: PO – GR – Invoice).
  - Hàng mua đang đi trên đường (*Goods in Transit*).
  - Phân bổ chi phí mua hàng (*Landed Cost Allocation*: vận chuyển, bốc xếp, bảo hiểm...).
  - Trả lại hàng mua (*Returns*), Chiết khấu thương mại & Chiết khấu thanh toán (*Discounts*).
  - Nhập khẩu (*Imports*) với Thuế nhập khẩu (*Customs Duty*) và Thuế GTGT hàng nhập khẩu (*Import VAT*).
  - Thuế nhà thầu nước ngoài (*Foreign Contractor Tax - FCT*).
  - Mua hàng không có hóa đơn & Bảng kê thu mua hàng hóa/dịch vụ mua vào không có hóa đơn `[VERIFY: mẫu bảng kê & điều kiện theo luật thuế TNDN hiện hành]`.
  - Báo cáo tuổi nợ (*AP Aging*), Đối chiếu công nợ nhà cung cấp (*Supplier Reconciliation*), Cờ khấu trừ VAT đầu vào (*Input VAT Deductibility Flags*).
- **Out of Scope:**
  - Quy trình đấu thầu, phê duyệt ngân sách mua sắm phức tạp nhiều cấp.
  - Giao dịch với cơ quan hải quan điện tử trực tiếp (chỉ nhập số liệu tờ khai hải quan).

---

## 2. Actors, Permissions, Segregation of Duties

| Actor | Quyền chính trên Module AP | Hạn chế / SoD |
|---|---|---|
| **Junior Data Entry** | Nhập *Draft* PO, GR, import file XML hóa đơn đầu vào, lập bảng kê mua hàng không hóa đơn (*Draft*). | **Cấm** *Post*, *Void*, tự duyệt ngoại lệ *Three-way match*, hoặc bật/tắt cờ khấu trừ VAT. |
| **Client-facing Accountant** | Thực hiện *Three-way match*, phân bổ *landed cost*, *Post* chứng từ mua hàng/nhập khẩu/FCT trong hạn mức, đối chiếu công nợ NCC. | Chỉ thao tác trên ~10 *clients* được giao. |
| **Chief Accountant** | Duyệt ngoại lệ *Three-way match* (chênh lệch giá/lượng), duyệt tờ khai FCT, *Void* chứng từ, duyệt điều chỉnh cờ VAT không khấu trừ. | Không tự xóa vật lý chứng từ; mọi ngoại lệ ghi *Audit Log*. |
| **Client Director** | Xem công nợ phải trả, tuổi nợ NCC, lịch thanh toán. | *Read-only*. |
| **Auditor / Tax Officer** | *Read-only* toàn bộ hồ sơ mua hàng, file XML gốc, bảng kê không hóa đơn, tờ khai hải quan, chứng từ FCT. | Không có quyền ghi/sửa. |

---

## 3. Process Flow (Mermaid)

```mermaid
flowchart LR
  subgraph Normal["Normal Path (3-Way Match)"]
    N1["Lập PO & Nhập kho (GR)"] --> N2["Import XML Hóa đơn đầu vào"]
    N2 --> N3["Validate XML (Chữ ký, Trùng, Toán học)"]
    N3 --> N4["3-Way Match (PO = GR = Invoice)"]
    N4 --> N5["Post Công nợ 331 & VAT 133"]
  end
  subgraph Exception["Exception & Tax Control"]
    E1["XML lỗi chữ ký / Trùng / Sai toán học"] --> E2["Chặn Import & Cảnh báo"]
    E3["Lệch 3-Way Match / Thiếu hóa đơn"] --> E4["Chờ Chief Accountant duyệt hoặc ghi Goods in Transit / Bảng kê"]
  end
  subgraph Correction["Returns & Discounts"]
    C1["Trả lại hàng / Giảm giá"] --> C2["Xuất hóa đơn trả hàng / điều chỉnh & Ghi giảm 331, 133"]
  end
  N3 --> E1
  N4 --> E3
  N5 --> C1
```

---

## 4. Master Data & Field List

| Entity | Field | Meaning | Mandatory | Validation | Legal Source |
|---|---|---|---|---|---|
| **Supplier** | `supplier_id`, `tax_code`, `name`, `is_foreign`, `is_related_party` | Thông tin NCC trong/ngoài nước | Yes | `tax_code` hợp lệ (nếu trong nước); gắn cờ *Foreign* cho FCT | Luật Quản lý thuế `[VERIFY]` |
| **Input E-Invoice** | `xml_hash`, `invoice_series`, `invoice_no`, `invoice_date`, `seller_tax_code`, `vat_deductible_flag` | Dữ liệu hóa đơn XML & cờ khấu trừ VAT | Yes (nếu có HĐ) | Chống trùng `(seller_tax_code, invoice_series, invoice_no)`; chữ ký số hợp lệ | Văn bản E-Invoice hiện hành `[VERIFY]` |
| **Purchase / Import** | `po_no`, `gr_no`, `customs_decl_no`, `import_duty`, `import_vat`, `landed_cost` | Tham chiếu PO, GR, Tờ khai HQ, chi phí mua | Conditional | `import_duty >= 0`, `import_vat >= 0` | Luật Thuế NK & VAT `[VERIFY]` |
| **No-Invoice Purchase** | `seller_name`, `id_card`, `item_desc`, `amount`, `schedule_ref` | Mua hàng không hóa đơn & bảng kê | Conditional | Đúng đối tượng được phép lập bảng kê `[VERIFY]` | Luật Thuế TNDN `[VERIFY]` |

---

## 5. Business Rules & Calculations (Worked Examples in VND)

1. **Kiểm tra XML đầu vào (`BR-AP-001`):** Kiểm tra trùng số hóa đơn + ký hiệu + MST người bán; kiểm tra sai số làm tròn toán học; lưu file XML gốc bất biến.
2. **Phân bổ Landed Cost (`BR-AP-002`):**
   - *Ví dụ:* Nhập kho 2 mặt hàng: Hàng A (`60,000,000 VND`), Hàng B (`40,000,000 VND`). Chi phí vận chuyển về kho = `5,000,000 VND` (chưa VAT). Phân bổ theo giá trị: Hàng A nhận `5,000,000 × 60% = 3,000,000 VND`; Hàng B nhận `5,000,000 × 40% = 2,000,000 VND`.
3. **Nhập khẩu (`BR-AP-003`):**
   - *Ví dụ:* Giá CIF = `100,000,000 VND`, Thuế NK 10% = `10,000,000 VND`. Giá tính VAT NK = `100,000,000 + 10,000,000 = 110,000,000 VND`. Thuế VAT NK 10% = `11,000,000 VND`. Giá vốn nhập kho = `110,000,000 VND` (nếu VAT NK được khấu trừ).
4. **Thuế nhà thầu FCT (`BR-AP-004`) `[VERIFY: tỷ lệ % VAT & CIT theo ngành]`:**
   - *Ví dụ (minh họa phương pháp trực tiếp — Gross):* Thanh toán dịch vụ phần mềm nước ngoài giá Net = `90,000,000 VND`, giả định tỷ lệ CIT = 5%, VAT = 5% `[VERIFY]`. Hệ thống tính thuế phải nộp thay theo công thức quy đổi Gross và hạch toán tách riêng phần thuế nộp thay.

---

## 6. Journal Entry Matrix (Circular 99/2025 vs. Circular 133/2016)

| Event | Debit | Credit | Amount Basis | VAT / CIT Effect | Source Document | TT 133/2016 Difference |
|---|---|---|---|---|---|---|
| **Mua hàng nhập kho (Có HĐ)** | TK 156 / 152 `[VERIFY]`<br>TK 133 `[VERIFY]` | TK 331 `[VERIFY]` | Giá chưa VAT + VAT | VAT khấu trừ nếu đủ ĐK; chi phí tính vào giá vốn khi xuất | Hóa đơn XML + Phiếu nhập kho | Tương tự |
| **Hàng mua đang đi đường** | TK 151 `[VERIFY]`<br>TK 133 `[VERIFY]` | TK 331 `[VERIFY]` | Giá trị hóa đơn đã nhận | Ghi nhận VAT theo hóa đơn | Hóa đơn XML (chưa có GR) | Tương tự |
| **Nhập khẩu (Thuế NK & VAT NK)** | TK 156 (Giá CIF + Thuế NK)<br>TK 133 (VAT NK) `[VERIFY]` | TK 331 (NCC)<br>TK 3333 (Thuế NK)<br>TK 33312 (VAT NK) `[VERIFY]` | Theo tờ khai hải quan | VAT NK được khấu trừ khi có chứng từ nộp thuế vào NSNN `[VERIFY]` | Tờ khai HQ + Giấy nộp tiền NSNN | Tương tự |
| **Trả lại hàng mua** | TK 331 `[VERIFY]` | TK 156 `[VERIFY]`<br>TK 133 `[VERIFY]` | Giá trị hàng trả lại | Giảm VAT đầu vào được khấu trừ | Hóa đơn trả hàng + Biên bản | Tương tự |

---

## 7. Tax Impact & Return Mapping

- **VAT:** Phân loại rõ hóa đơn đầu vào theo `vat_deductible_flag` (Được khấu trừ / Không được khấu trừ / Dùng chung cho SXKD chịu thuế và không chịu thuế để phân bổ cuối kỳ) `[VERIFY]`.
- **CIT:** Chi phí mua hàng không hóa đơn chỉ được trừ khi có đủ **Bảng kê thu mua** đúng đối tượng và chứng từ chi tiền `[VERIFY]`.
- **FCT:** Tổng hợp số thuế VAT & CIT nộp thay nhà thầu lên tờ khai FCT theo từng lần phát sinh hoặc theo tháng `[VERIFY]`.

---

## 8. Vouchers, Ledgers, Reports & Printed Forms

- **Vouchers:** Đơn mua hàng (PO), Phiếu nhập kho (GR), Phiếu nhập khẩu, Bảng kê mua hàng không hóa đơn `[VERIFY: mã mẫu]`, Biên bản trả lại hàng.
- **Ledgers & Reports:** Sổ chi tiết công nợ phải trả (TK 331) theo từng NCC, Báo cáo tuổi nợ phải trả (*AP Aging*: 0–30, 31–60, 61–90, >90 ngày), Bảng kê hóa đơn đầu vào, Bảng đối chiếu công nợ NCC.

---

## 9. Integrations & Import/Export

- **Import:** Kéo/thả hàng loạt file **XML** hóa đơn điện tử đầu vào để tự động bóc tách dữ liệu, kiểm tra trùng & chữ ký số; import bảng kê hải quan từ Excel.
- **Export:** Xuất Bảng kê hóa đơn đầu vào, Bảng đối chiếu công nợ NCC, Báo cáo tuổi nợ ra Excel/PDF.

---

## 10. Controls, Audit Trail, Period-Lock Behaviour

- **Duplicate Invoice Control:** Chặn tuyệt đối việc hạch toán 2 lần cùng một hóa đơn (`seller_tax_code + invoice_series + invoice_no`).
- **Audit Trail:** Lưu vết mọi thay đổi `vat_deductible_flag`, duyệt ngoại lệ *Three-way match*, *Void* chứng từ mua hàng.
- **Period-Lock:** Kỳ đã khóa chặn mọi thao tác lập/sửa/hủy PO/GR/Hóa đơn đầu vào trong kỳ đó.

---

## 11. Requirements & Acceptance Criteria

- **BR-AP-001 (MUST):** Hệ thống **MUST** bóc tách file XML hóa đơn đầu vào, kiểm tra trùng lặp `(seller_tax_code, invoice_series, invoice_no)` và sai lệch toán học trước khi cho phép *Post*.
  - *AC (Negative):* **Given** hóa đơn `0000123` ký hiệu `1C26TAA` của MST `0101234567` đã *Posted*, **When** người dùng import lại đúng file XML đó, **Then** hệ thống chặn và báo lỗi `DUPLICATE_INVOICE`.
- **BR-AP-002 (MUST):** Hệ thống **MUST** hỗ trợ phân bổ *Landed Cost* vào giá trị nhập kho theo tiêu thức giá trị hoặc số lượng.
  - *AC:* **Given** GR gồm 2 mặt hàng tổng `100,000,000 VND` và chi phí vận chuyển `5,000,000 VND`, **When** phân bổ theo giá trị, **Then** tổng giá trị nhập kho tăng đúng `5,000,000 VND` (sai số làm tròn = 0).
- **BR-AP-003 (MUST):** Hệ thống **MUST** gắn cờ `vat_deductible_flag` cho mọi hóa đơn đầu vào và tự động loại khỏi khấu trừ VAT nếu không đủ điều kiện (ví dụ: chi tiền mặt $\ge 5,000,000$ VND `[VERIFY]`).
  - *AC (Boundary):* **Given** hóa đơn nhập khẩu có VAT NK `11,000,000 VND` nhưng chưa có chứng từ nộp thuế vào NSNN, **When** lập bảng kê VAT, **Then** hệ thống chưa đưa `11,000,000 VND` vào chỉ tiêu khấu trừ.

---

## 12. Open Questions & `[VERIFY]` Items

- `[VERIFY]` Quy định hiện hành về kiểm tra trạng thái người bán (ngừng hoạt động/bỏ trốn) khi *on-premise* bị hạn chế internet.
- `[VERIFY]` Mẫu bảng kê thu mua hàng hóa/dịch vụ không có hóa đơn và danh mục ngành hàng được phép lập bảng kê theo Luật Thuế TNDN hiện hành.
- `[VERIFY]` Tỷ lệ % thuế GTGT và thuế TNDN đối với từng loại hình dịch vụ/hàng hóa của nhà thầu nước ngoài (FCT).
- **Open Question:** Khi *Three-way match* có chênh lệch nhỏ do làm tròn (ví dụ $\le 1,000$ VND), hệ thống có cho phép cấu hình *tolerance threshold* tự động bỏ qua không?
