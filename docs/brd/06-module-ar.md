# Module AR — Accounts Receivable & Revenue (Bán hàng & Công nợ phải thu)

---

## 1. Objective, Scope, Out of Scope

- **Objective:** Quản lý toàn diện chu trình bán hàng (*Order-to-Cash*), tách bạch **thời điểm ghi nhận doanh thu kế toán** và **thời điểm lập hóa đơn theo Nghị định 254/2026** `[VERIFY: điều/khoản cụ thể]`, hỗ trợ đầy đủ nghiệp vụ hóa đơn điện tử (kể cả máy tính tiền, điều chỉnh/thay thế, thông báo sai sót), đại lý, khuyến mại, công nợ và dự phòng nợ khó đòi.
- **In Scope:**
  - *Quotation to Collection*: Báo giá → Đơn bán hàng (SO) → Xuất kho/Nghiệm thu → Hóa đơn → Thu tiền.
  - *Revenue Recognition* vs. *Invoice Issue Timing* (Nghị định 254/2026 `[VERIFY]`).
  - Tất cả loại hóa đơn & ký hiệu hóa đơn (*Invoice Types & Symbols*), Hóa đơn khởi tạo từ máy tính tiền (*Cash-register Invoices*).
  - Điều chỉnh (*Adjustment*), Thay thế (*Replacement*), Thông báo sai sót (*Error Notices*).
  - Chiết khấu (*Discounts*), Khuyến mại (*Promotions*), Hàng bán bị trả lại (*Returns*), Bán hàng đại lý (*Agency Sales*), Đặt cọc (*Deposits*).
  - Tích hợp nhà cung cấp HĐĐT qua **file xuất (Excel/XML)** hoặc **kết nối *on-demand*** (do internet hạn chế) với cơ chế *retry* và *idempotency*.
  - Hạn mức tín dụng (*Credit Limits*), Tuổi nợ phải thu (*AR Aging*), Trích lập dự phòng nợ phải thu khó đòi (*Doubtful Debt Provision*).
- **Out of Scope:**
  - Quản lý POS bán lẻ thời gian thực tại quầy (chỉ nhận dữ liệu tổng hợp/hóa đơn máy tính tiền).
  - Quản lý CRM, hoa hồng nhân viên kinh doanh phức tạp.

---

## 2. Actors, Permissions, Segregation of Duties

| Actor | Quyền chính trên Module AR | Hạn chế / SoD |
|---|---|---|
| **Junior Data Entry** | Tạo *Draft* Báo giá, SO, Đề nghị xuất hóa đơn, Phiếu xuất kho. | **Cấm** phát hành hóa đơn chính thức, *Post* doanh thu, sửa hạn mức tín dụng, *Void* hóa đơn. |
| **Client-facing Accountant** | *Post* doanh thu, phát hành/đồng bộ HĐĐT, lập thông báo sai sót, theo dõi tuổi nợ & đối chiếu công nợ KH. | Chỉ thao tác trên ~10 *clients* được giao. |
| **Chief Accountant** | Duyệt vượt *Credit Limit*, duyệt hóa đơn điều chỉnh/thay thế trọng yếu, duyệt trích lập/hoàn nhập dự phòng nợ khó đòi. | Mọi ngoại lệ & điều chỉnh ghi *Audit Log*. |
| **Client Director** | Xem doanh thu (*Management View*), tuổi nợ KH, phê duyệt hạn mức tín dụng. | *Read-only* sổ sách kế toán. |
| **Auditor / Tax Officer** | *Read-only* toàn bộ hợp đồng, SO, HĐĐT (XML/PDF), thông báo sai sót, bảng tính dự phòng nợ khó đòi. | Không có quyền ghi/sửa. |

---

## 3. Process Flow (Mermaid)

```mermaid
flowchart LR
  subgraph Normal["Normal Path (Quotation to Collection)"]
    N1["Báo giá / Đơn hàng (SO)"] --> N2["Kiểm tra Credit Limit"]
    N2 --> N3["Giao hàng / Nghiệm thu"]
    N3 --> N4["Ghi nhận Doanh thu & Phát hành HĐĐT (On-demand / File)"]
    N4 --> N5["Thu tiền & Bù trừ công nợ 131"]
  end
  subgraph Exception["Exception Path"]
    E1["Vượt Credit Limit / Lỗi kết nối HĐĐT"] --> E2["Chờ Chief Accountant duyệt / Retry với Idempotency Key"]
  end
  subgraph Correction["Adjustment, Replacement & Error Notice"]
    C1["Sai sót HĐĐT sau phát hành"] --> C2{"Loại sai sót?"}
    C2 -- "Sai thông tin không đổi tiền" --> C3["Gửi Thông báo sai sót (không hủy HĐ)"]
    C2 -- "Sai tiền / thuế suất / hàng hóa" --> C4["Lập HĐ Điều chỉnh hoặc Thay thế & Ghi sổ bổ sung/đảo"]
  end
  N2 --> E1
  N4 --> E1
  N4 --> C1
```

---

## 4. Master Data & Field List

| Entity | Field | Meaning | Mandatory | Validation | Legal Source |
|---|---|---|---|---|---|
| **Customer** | `customer_id`, `tax_code`, `name`, `credit_limit`, `payment_terms` | Thông tin KH & hạn mức tín dụng | Yes | `credit_limit >= 0` | Quản trị nội bộ |
| **Output E-Invoice** | `invoice_type`, `symbol`, `invoice_no`, `issue_date`, `status`, `idempotency_key` | Loại HĐ, ký hiệu, số HĐ, trạng thái | Yes | `idempotency_key` duy nhất chống phát hành trùng | NĐ 254/2026 `[VERIFY]` |
| **Revenue Schedule** | `recognition_date`, `invoice_date`, `deferred_flag` | Tách ngày ghi nhận DT kế toán vs. ngày xuất HĐ | Yes | Tự động tính chênh lệch tạm thời nếu khác kỳ | TT 99/2025 `[VERIFY]`, Luật CIT `[VERIFY]` |
| **Doubtful Debt** | `overdue_days`, `provision_rate`, `provision_amount` | Tuổi nợ & tỷ lệ trích lập dự phòng | Conditional | Tỷ lệ trích lập *date-effective* theo quy định dự phòng | Thông tư trích lập dự phòng `[VERIFY]` |

---

## 5. Business Rules & Calculations (Worked Examples in VND)

1. **Chênh lệch thời điểm ghi nhận Doanh thu vs. Thời điểm xuất Hóa đơn (`BR-AR-001`):**
   - *Ví dụ:* Công ty dịch vụ thu tiền trước 12 tháng vào `01/11/2026` trị giá `120,000,000 VND` + VAT 10% (`12,000,000 VND`). Theo **NĐ 254/2026/NĐ-CP Điều 9.2**, phải xuất hóa đơn toàn bộ `120,000,000 VND` + VAT `12,000,000 VND` tại thời điểm thu tiền (**ngoại trừ tiền đặt cọc** theo Bộ luật Dân sự để bảo đảm thực hiện hợp đồng cung cấp dịch vụ).
   - *Accounting Treatment:* Tháng 11 ghi nhận Doanh thu chưa thực hiện (`3387`) `120,000,000 VND`, chỉ phân bổ vào Doanh thu (`511`) `10,000,000 VND/tháng`.
   - *Tax Treatment:* Kê khai VAT đầu ra `12,000,000 VND` ngay tháng 11; Doanh thu tính thuế CIT theo quy định hiện hành `[VERIFY: xử lý chênh lệch tạm thời CIT]`.
2. **Chiết khấu thương mại (`BR-AR-002`):** Giảm trực tiếp trên hóa đơn hoặc lập hóa đơn điều chỉnh giảm khi đạt sản lượng cuối kỳ.
3. **Dự phòng nợ phải thu khó đòi (`BR-AR-003`) `[VERIFY: khung tỷ lệ trích lập hiện hành]`:**
   - *Ví dụ:* Khoản phải thu `100,000,000 VND` quá hạn 8 tháng, giả định tỷ lệ trích lập theo khung là 30% `[VERIFY]` → Mức dự phòng = `30,000,000 VND`.

---

## 6. Journal Entry Matrix (Circular 99/2025 vs. Circular 133/2016)

| Event | Debit | Credit | Amount Basis | VAT / CIT Effect | Source Document | TT 133/2016 Difference |
|---|---|---|---|---|---|---|
| **Bán hàng thu tiền / công nợ** | TK 111 / 112 / 131 `[VERIFY]` | TK 511 `[VERIFY]`<br>TK 33311 `[VERIFY]` | Giá bán chưa VAT + VAT | Phát sinh VAT đầu ra & DT tính CIT | Hóa đơn đầu ra + PXK / Biên bản nghiệm thu | Tương tự |
| **Xuất HĐ thu tiền trước (Doanh thu chưa thực hiện)** | TK 111 / 112 / 131 `[VERIFY]` | TK 3387 `[VERIFY]`<br>TK 33311 `[VERIFY]` | Tổng tiền thu trước | Kê khai VAT đầu ra ngay; CIT theo kỳ phân bổ/thu tiền `[VERIFY]` | Hóa đơn đầu ra + Hợp đồng | Tương tự |
| **Bán hàng đại lý (Bên giao đại lý)** | TK 131 (Đại lý)<br>TK 641 (Hoa hồng) `[VERIFY]` | TK 511<br>TK 33311 | Giá bán đúng giá quy định | VAT đầu ra trên giá bán; hoa hồng đại lý là chi phí được trừ | Hóa đơn bán hàng + Bảng kê đại lý | TT 133 dùng TK 642 cho chi phí bán hàng `[VERIFY]` |
| **Trích lập dự phòng nợ khó đòi** | TK 642 `[VERIFY]` | TK 2293 `[VERIFY]` | `Nợ quá hạn × Tỷ lệ %` | Được trừ CIT nếu đủ hồ sơ nợ quá hạn `[VERIFY]` | Bảng tính dự phòng + Hồ sơ đối chiếu nợ | Tương tự |

---

## 7. Tax Impact & Return Mapping

- **VAT:** Toàn bộ hóa đơn bán ra (bao gồm hóa đơn máy tính tiền, điều chỉnh, thay thế) tự động tổng hợp lên Bảng kê bán ra và Tờ khai VAT theo ngày lập hóa đơn.
- **CIT:** Theo dõi riêng chênh lệch giữa Doanh thu kế toán (`511`) và Doanh thu xuất hóa đơn (`3387` / hàng khuyến mại) để quyết toán CIT chính xác.

---

## 8. Vouchers, Ledgers, Reports & Printed Forms

- **Vouchers:** Báo giá, Đơn bán hàng (SO), Phiếu xuất kho, Hóa đơn GTGT/Bán hàng/Máy tính tiền, Thông báo sai sót, Biên bản điều chỉnh/thu hồi hóa đơn.
- **Ledgers & Reports:** Sổ chi tiết công nợ phải thu (TK 131) theo khách hàng, Báo cáo tuổi nợ (*AR Aging*), Báo cáo doanh thu theo mặt hàng/nhân viên/chi nhánh, Bảng kê hóa đơn đầu ra, Bảng tính dự phòng nợ phải thu khó đòi.

---

## 9. Integrations & Import/Export

- **E-Invoice Provider Integration:** Hỗ trợ 2 chế độ:
  1. **Offline/File Export:** Xuất file Excel/XML chuẩn để đẩy lên cổng nhà cung cấp HĐĐT, sau đó import lại kết quả (số hóa đơn, mã CQT, PDF/XML).
  2. **On-demand Connection:** Khi có internet, gọi API phát hành hóa đơn theo yêu cầu với **Idempotency Key** (tránh cấp trùng số hóa đơn khi mất mạng giữa chừng) và **Retry** tự động.
- **Export:** Xuất Bảng kê bán ra, Đối chiếu công nợ KH, Báo cáo tuổi nợ ra Excel/PDF.

---

## 10. Controls, Audit Trail, Period-Lock Behaviour

- **Credit Limit Control:** Cảnh báo hoặc chặn tạo SO/xuất hàng nếu `Công nợ hiện tại + Giá trị đơn mới > Credit Limit` (cần *Chief Accountant* duyệt ngoại lệ).
- **Idempotency:** Mọi yêu cầu phát hành HĐĐT gắn `idempotency_key` duy nhất; tuyệt đối không phát hành 2 hóa đơn cho cùng 1 giao dịch.
- **Period-Lock:** Kỳ đã khóa chặn lập/sửa/hủy SO, hóa đơn bán ra, bút toán doanh thu trong kỳ đó.

---

## 11. Requirements & Acceptance Criteria

- **BR-AR-001 (MUST):** Hệ thống **MUST** hỗ trợ tách bạch *Ngày ghi nhận doanh thu kế toán* và *Ngày lập hóa đơn* theo **NĐ 254/2026/NĐ-CP Điều 9.1–9.2** (bao gồm phân biệt *thu tiền trước dịch vụ* phải xuất hóa đơn vs. *tiền đặt cọc* theo Bộ luật Dân sự được loại trừ).
  - *AC:* **Given** hợp đồng dịch vụ 12 tháng thu tiền trước `120,000,000 VND` ngày `01/11/2026`, **When** phát hành hóa đơn toàn bộ giá trị, **Then** VAT đầu ra ghi nhận 100% ở tháng 11, còn Doanh thu kế toán ghi nhận `10,000,000 VND` ở tháng 11 và `110,000,000 VND` treo trên `3387`.
- **BR-AR-002 (MUST):** Kết nối *on-demand* tới nhà cung cấp HĐĐT **MUST** sử dụng `idempotency_key` và cơ chế *retry* an toàn.
  - *AC (Negative/Boundary):* **Given** mạng chập chờn khi gửi yêu cầu phát hành hóa đơn với `idempotency_key = K1`, **When** hệ thống *retry* 3 lần, **Then** nhà cung cấp HĐĐT chỉ phát hành duy nhất 1 số hóa đơn cho `K1`.
- **BR-AR-003 (MUST):** Hệ thống **MUST** cảnh báo/chặn khi đơn hàng mới làm vượt *Credit Limit* của khách hàng.
  - *AC:* **Given** KH A có `credit_limit = 100,000,000 VND`, nợ hiện tại `80,000,000 VND`, **When** tạo SO mới `30,000,000 VND`, **Then** hệ thống chặn và yêu cầu *Chief Accountant* phê duyệt ngoại lệ.

---

## 12. Open Questions & `[VERIFY]` Items

- **Đã xác minh (`2026-12-07`):** **NĐ 254/2026/NĐ-CP** (Điều 9 thời điểm lập hóa đơn, Điều 10.9.b hóa đơn máy tính tiền không bắt buộc chữ ký số) & **TT 91/2026/TT-BTC** (xử lý hóa đơn điện tử đã lập, ký hiệu mẫu).
- `[VERIFY]` Bản gốc **Thông tư 48/2019/TT-BTC** (khung tỷ lệ trích lập dự phòng nợ phải thu khó đòi — hiện mới có bản sửa đổi **TT 24/2022/TT-BTC**).
- **Open Question:** Công ty dịch vụ kế toán có trực tiếp bấm nút phát hành HĐĐT thay khách hàng không, hay chỉ lập dữ liệu nháp để khách hàng tự ký số phát hành?
