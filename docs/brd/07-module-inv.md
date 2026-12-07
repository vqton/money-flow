# Module INV — Inventory & Costing (Kho & Giá vốn hàng bán)

---

## 1. Objective, Scope, Out of Scope

- **Objective:** Quản lý chặt chẽ nhập – xuất – tồn kho cho doanh nghiệp thương mại (*trading*) và dịch vụ (*services*), hỗ trợ đầy đủ phương pháp tính giá xuất kho theo chế độ kế toán Việt Nam (**TT 99/2025** & **TT 133/2016**), kiểm soát lô/serial, xử lý giao dịch lùi ngày, dự phòng giảm giá hàng tồn kho (NRV) và đối chiếu khớp 100% với Sổ cái (GL).
- **In Scope:**
  - Danh mục Vật tư hàng hóa (*Items*), Đơn vị tính & Quy đổi (*Units & Conversions*).
  - Kho (*Warehouses*), Lô & Hạn sử dụng (*Lots/Expiry*), Số Serial/IMEI (*Serials*).
  - Nhập kho (*Receipts*), Xuất kho (*Issues*), Điều chuyển kho (*Transfers*).
  - Hàng gửi bán (*Consignment*), Hàng khuyến mại (*Promotional Goods*), Hàng tiêu dùng nội bộ (*Internal-use Goods*).
  - Phương pháp tính giá xuất kho (*Costing*): Đích danh (*Specific*), Bình quân gia quyền tức thời (*Moving Weighted Average*), Bình quân gia quyền cuối kỳ (*Periodic Weighted Average*), Nhập trước – Xuất trước (*FIFO*).
  - Giao dịch lùi ngày & Tính lại giá xuất kho (*Backdated Transactions & Recalculation*).
  - Chính sách âm kho (*Negative Stock Policy*), Kiểm kê kho & Xử lý chênh lệch (*Stock Count & Variance*).
  - Dự phòng giảm giá hàng tồn kho (*Net Realisable Value - NRV Provision*), Đối chiếu Kho – Sổ cái (*Reconciliation to GL*).
- **Out of Scope:**
  - Hoạch định sản xuất, định mức nguyên vật liệu (BOM/MRP) phức tạp (do phạm vi chỉ gồm *Trading & Services*).
  - Quản lý vị trí kệ/bin (*WMS* nâng cao) hoặc tích hợp cân điện tử/RFID thời gian thực.

---

## 2. Actors, Permissions, Segregation of Duties

| Actor | Quyền chính trên Module INV | Hạn chế / SoD |
|---|---|---|
| **Junior Data Entry** | Lập *Draft* Phiếu nhập, Phiếu xuất, Điều chuyển, Phiếu kiểm kê. | **Cấm** *Post*, *Void*, chạy tính lại giá xuất kho, hoặc duyệt xử lý chênh lệch kiểm kê. |
| **Client-facing Accountant** | *Post* nhập/xuất/điều chuyển, chạy tính giá xuất kho, đối chiếu Kho – Sổ cái cho ~10 *clients* được giao. | Không được tự duyệt xóa/hủy chênh lệch kiểm kê trọng yếu. |
| **Chief Accountant** | Cấu hình phương pháp tính giá xuất kho (theo năm tài chính), duyệt xử lý thừa/thiếu kiểm kê, duyệt trích lập/hoàn nhập dự phòng NRV, cho phép/chặn âm kho. | Không thay đổi phương pháp tính giá giữa năm tài chính (nguyên tắc nhất quán). |
| **Client Director** | Xem báo cáo tồn kho, hàng chậm luân chuyển, giá vốn (*Management View*). | *Read-only*. |
| **Auditor / Tax Officer** | *Read-only* thẻ kho, sổ chi tiết vật tư, bảng tính giá xuất kho, biên bản kiểm kê, hồ sơ dự phòng NRV. | Không có quyền ghi/sửa. |

---

## 3. Process Flow (Mermaid)

```mermaid
flowchart LR
  subgraph Normal["Normal Path"]
    N1["Lập Nhập / Xuất / Điều chuyển (Draft)"] --> N2["Kiểm tra Tồn kho, Lô/Serial & Period Open"]
    N2 --> N3["Ghi sổ (Posted) & Tính giá vốn"]
    N3 --> N4["Cập nhật Thẻ kho & Đẩy bút toán GL"]
  end
  subgraph Exception["Exception Path"]
    E1["Xuất vượt tồn kho (Negative Stock)"] --> E2["Chặn Post (hoặc Cảnh báo nếu cấu hình cho phép)"]
    E3["Giao dịch lùi ngày (Backdated)"] --> E4["Đánh dấu kỳ cần Recalculate giá xuất kho"]
  end
  subgraph Correction["Stock Count & NRV"]
    C1["Kiểm kê kho cuối kỳ"] --> C2["Lập Biên bản xử lý thừa/thiếu"]
    C2 --> C3["Đánh giá NRV & Trích lập dự phòng (nếu NRV < Giá gốc)"]
  end
  N2 --> E1
  N2 --> E3
  N4 --> C1
```

---

## 4. Master Data & Field List

| Entity | Field | Meaning | Mandatory | Validation | Legal Source |
|---|---|---|---|---|---|
| **Item** | `item_code`, `name`, `base_uom`, `costing_method`, `track_lot`, `track_serial` | Mã hàng, ĐVT chuẩn, phương pháp giá vốn, theo dõi Lô/Serial | Yes | `costing_method` khóa theo *fiscal year* | TT 99/2025 `[VERIFY]`, TT 133/2016 `[VERIFY]` |
| **UOM Conversion** | `from_uom`, `to_uom`, `conversion_factor` | Hệ số quy đổi ĐVT (ví dụ: 1 Thùng = 24 Lon) | Conditional | `conversion_factor > 0` | Quản trị kho |
| **Warehouse** | `wh_code`, `name`, `gl_inventory_account`, `allow_negative_stock` | Kho hàng & TK kho mặc định (156/152...) | Yes | Mặc định `allow_negative_stock = false` | TT 99/2025 `[VERIFY]` |
| **Lot / Serial** | `lot_no`, `expiry_date`, `serial_no` | Quản lý theo Lô (HSD) hoặc Serial duy nhất | Conditional | `serial_no` duy nhất khi tồn kho | Quản trị & bảo hành |

---

## 5. Business Rules & Calculations (Worked Examples in VND)

1. **Phương pháp Bình quân gia quyền cuối kỳ (`BR-INV-001`):**
   - *Ví dụ:* Tồn đầu kỳ: 100 cái × `10,000 VND` = `1,000,000 VND`. Nhập trong kỳ: 100 cái × `12,000 VND` = `1,200,000 VND`.
   - Đơn giá bình quân = `(1,000,000 + 1,200,000) / (100 + 100) = 11,000 VND/cái`. Xuất 150 cái → Giá vốn = `150 × 11,000 = 1,650,000 VND`.
2. **Phương pháp FIFO (`BR-INV-002`):**
   - Với số liệu trên, xuất 150 cái: lấy 100 cái lô đầu (`1,000,000 VND`) + 50 cái lô sau (`50 × 12,000 = 600,000 VND`) → Tổng giá vốn = `1,600,000 VND`.
3. **Giao dịch lùi ngày (*Backdated*) (`BR-INV-003`):** Nếu nhập/xuất bổ sung chứng từ có ngày nhỏ hơn chứng từ đã *Post* trong kỳ còn mở (với *Moving Average* hoặc *FIFO*), hệ thống tự động đánh dấu cần chạy **Recalculation** từ ngày chứng từ lùi đến cuối kỳ để cập nhật lại giá vốn chính xác.
4. **Dự phòng giảm giá HTK — NRV (`BR-INV-004`):**
   - *Ví dụ:* Hàng X tồn 100 cái, giá gốc = `500,000 VND/cái` (`50,000,000 VND`). Giá trị thuần có thể thực hiện được (NRV = Giá bán ước tính - Chi phí bán ước tính) = `420,000 VND/cái` (`42,000,000 VND`). Mức trích lập dự phòng = `50,000,000 - 42,000,000 = 8,000,000 VND`.

---

## 6. Journal Entry Matrix (Circular 99/2025 vs. Circular 133/2016)

| Event | Debit | Credit | Amount Basis | VAT / CIT Effect | Source Document | TT 133/2016 Difference |
|---|---|---|---|---|---|---|
| **Xuất kho bán hàng** | TK 632 `[VERIFY]` | TK 156 `[VERIFY]` | Giá vốn tính theo phương pháp đã chọn | Chi phí được trừ CIT tương ứng doanh thu | Phiếu xuất kho + Bảng tính giá vốn | Tương tự |
| **Xuất hàng gửi bán (Consignment)** | TK 157 `[VERIFY]` | TK 156 `[VERIFY]` | Giá gốc hàng gửi bán | Chưa ghi nhận DT/CIT đến khi bên nhận bán được hàng | Phiếu xuất kho gửi bán | Tương tự |
| **Xuất hàng khuyến mại / Tiêu dùng nội bộ** | TK 641 / 642 `[VERIFY]` | TK 156 `[VERIFY]` | Giá vốn hàng xuất | Kiểm tra điều kiện xuất hóa đơn khuyến mại/nội bộ theo NĐ 254/2026 `[VERIFY]` | Phiếu xuất kho + Chương trình KM | TT 133 dùng TK 642 `[VERIFY]` |
| **Trích lập dự phòng giảm giá HTK** | TK 632 `[VERIFY]` | TK 2294 `[VERIFY]` | `Giá gốc - NRV` (nếu `NRV < Giá gốc`) | Được trừ CIT nếu đủ hồ sơ chứng minh giảm giá `[VERIFY]` | Bảng tính NRV + Chứng từ giá thị trường | Tương tự |

---

## 7. Tax Impact & Return Mapping

- **VAT:** Hàng khuyến mại (có đăng ký/không đăng ký Sở Công Thương) và hàng tiêu dùng nội bộ thực hiện xuất hóa đơn và kê khai VAT theo quy định hiện hành `[VERIFY: NĐ 254/2026 & Luật VAT]`.
- **CIT:** Hao hụt định mức trong kho được tính chi phí được trừ; hao hụt vượt định mức hoặc thiếu kiểm kê không rõ nguyên nhân phải loại khỏi chi phí được trừ CIT (trừ trường hợp bất khả kháng có hồ sơ) `[VERIFY]`.

---

## 8. Vouchers, Ledgers, Reports & Printed Forms

- **Vouchers:** Phiếu nhập kho, Phiếu xuất kho, Phiếu điều chuyển kho, Biên bản kiểm kê hàng tồn kho.
- **Ledgers & Reports:** Thẻ kho (theo số lượng), Sổ chi tiết vật tư hàng hóa (số lượng & giá trị), Báo cáo nhập – xuất – tồn, Báo cáo tồn theo Lô/Hạn sử dụng/Serial, Báo cáo đối chiếu Kho – Sổ cái (TK 152/156 vs. Tổng tồn kho).

---

## 9. Integrations & Import/Export

- **Import:** Import danh mục hàng hóa, số dư tồn kho đầu kỳ (kèm Lô/Serial), bảng kiểm kê từ Excel/CSV.
- **Export:** Xuất Báo cáo nhập – xuất – tồn, Thẻ kho, Bảng tính giá xuất kho ra Excel/PDF.

---

## 10. Controls, Audit Trail, Period-Lock Behaviour

- **Negative Stock Policy:** Mặc định chặn xuất âm kho tại thời điểm *Post*. Nếu *Chief Accountant* bật chế độ cho phép tạm âm trong kỳ, hệ thống **bắt buộc** phải xử lý hết âm kho trước khi *Period Close*.
- **GL Reconciliation:** Tự động cảnh báo nếu `Tổng giá trị tồn kho != Số dư TK 15x trên GL` (ví dụ do hạch toán tay trực tiếp vào TK 156 trên GL).
- **Period-Lock:** Kỳ đã khóa chặn mọi phiếu nhập/xuất/điều chuyển và chặn chạy lại *Recalculation* trong kỳ đó.

---

## 11. Requirements & Acceptance Criteria

- **BR-INV-001 (MUST):** Hệ thống **MUST** hỗ trợ 4 phương pháp tính giá xuất kho (*Specific, Moving Weighted Average, Periodic Weighted Average, FIFO*) và khóa không cho đổi phương pháp giữa *fiscal year*.
  - *AC:* **Given** công ty chọn *FIFO* cho năm 2026 và đã có giao dịch *Posted*, **When** người dùng cố đổi sang *Weighted Average* trong năm 2026, **Then** hệ thống từ chối (`METHOD_LOCKED_FOR_FISCAL_YEAR`).
- **BR-INV-002 (MUST):** Hệ thống **MUST** chặn xuất kho gây âm số lượng tồn (khi `allow_negative_stock = false`).
  - *AC (Negative):* **Given** mặt hàng A tồn `10 cái` tại Kho 1, **When** kế toán *Post* Phiếu xuất `12 cái`, **Then** hệ thống trả lỗi `INSUFFICIENT_STOCK` và không ghi sổ.
- **BR-INV-003 (MUST):** Khi có giao dịch lùi ngày (*backdated*), hệ thống **MUST** hỗ trợ tính lại (*Recalculate*) giá vốn từ ngày giao dịch lùi đến cuối kỳ mở.
  - *AC:* **Given** đã xuất kho ngày `2026-11-20`, **When** nhập bổ sung Phiếu nhập ngày `2026-11-15` và chạy *Recalculate*, **Then** đơn giá xuất ngày `2026-11-20` được cập nhật lại chính xác và đồng bộ sang GL.

---

## 12. Open Questions & `[VERIFY]` Items

- `[VERIFY]` Quy định xuất hóa đơn và tính thuế GTGT/TNDN đối với hàng khuyến mại, hàng biếu tặng, hàng tiêu dùng nội bộ theo Nghị định 254/2026 và Luật Thuế GTGT/TNDN hiện hành.
- `[VERIFY]` Hồ sơ chứng minh mức độ giảm giá hàng tồn kho (NRV) để được tính vào chi phí được trừ CIT.
- **Open Question:** Công ty có nhu cầu quản lý tồn kho theo **nhiều đơn vị tính quy đổi** ngay trên màn hình bán hàng/mua hàng không, hay chỉ quy đổi về ĐVT chuẩn khi nhập liệu?
