# Module COST — Costing, Profitability & Budgeting (Giá thành, Lợi nhuận & Ngân sách)

---

## 1. Objective, Scope, Out of Scope

- **Objective:** Tập hợp chi phí trực tiếp, phân bổ chi phí chung cho các hợp đồng dịch vụ/dự án, theo dõi chi phí dở dang (WIP), phân tích biên lợi nhuận công ty thương mại (*Trading Margin*) và kiểm soát ngân sách (*Budget vs. Actual*) phục vụ cả **Accounting Treatment** (tính giá vốn dịch vụ) và **Management View**.
- **In Scope:**
  - Trung tâm chi phí (*Cost Centres* / Bộ phận).
  - Tính giá thành dự án & hợp đồng dịch vụ (*Project & Service-Job Costing*).
  - Chi phí SXKD dở dang (*Work in Progress - WIP*).
  - Phân bổ chi phí chung (*Overhead Allocation* theo doanh thu, nhân công, giờ công, hoặc tỷ lệ cố định).
  - Lợi nhuận theo hợp đồng (*Contract Profitability*).
  - Phân tích biên lợi nhuận công ty thương mại (*Trading-Company Margin Analysis* theo mặt hàng, nhóm hàng, khách hàng, nhân viên).
  - Ngân sách vs. Thực tế (*Budget vs. Actual*).
- **Out of Scope:**
  - Giá thành sản xuất công nghiệp hàng loạt (BOM nhiều cấp, định mức hao hụt máy móc — ngoài phạm vi *Trading & Services*).

---

## 2. Actors, Permissions, Segregation of Duties

| Actor | Quyền chính trên Module COST | Hạn chế / SoD |
|---|---|---|
| **Junior Data Entry** | Gắn mã *Cost Centre* / *Project* / *Contract* khi nhập *Draft* chứng từ chi phí. | **Cấm** chạy phân bổ chi phí chung, kết chuyển giá vốn WIP hoặc sửa ngân sách đã duyệt. |
| **Client-facing Accountant** | Chạy phân bổ *Overhead*, kết chuyển WIP sang giá vốn (632), lập báo cáo *Margin* & *Budget vs. Actual* cho ~10 *clients*. | Không tự ý thay đổi tiêu thức phân bổ giữa kỳ mà không có duyệt của *Chief Accountant*. |
| **Chief Accountant** | Duyệt tiêu thức phân bổ *Overhead*, duyệt đánh giá WIP cuối kỳ, phê duyệt ngân sách (*Budget*). | Mọi thay đổi tiêu thức phân bổ ghi *Audit Log*. |
| **Client Director** | Xem báo cáo *Contract Profitability*, *Trading Margin*, *Budget vs. Actual* (*Management View*). | *Read-only*. |
| **Auditor / Tax Officer** | *Read-only* bảng tập hợp chi phí, bảng phân bổ chi phí chung, bảng tính WIP & giá vốn dịch vụ. | Không có quyền ghi/sửa. |

---

## 3. Process Flow (Mermaid)

```mermaid
flowchart LR
  subgraph Normal["Normal Path (Service-Job Costing & WIP)"]
    N1["Tập hợp Chi phí trực tiếp theo Project/Contract"] --> N2["Chạy Phân bổ Overhead cuối kỳ"]
    N2 --> N3{"Hợp đồng đã nghiệm thu?"}
    N3 -- "Chưa" --> N4["Treo Dở dang (WIP - TK 154)"]
    N3 -- "Đã nghiệm thu" --> N5["Kết chuyển Giá vốn (TK 632)"]
  end
  subgraph Margin["Trading & Budget View"]
    M1["So sánh Doanh thu - Giá vốn (Trading Margin)"]
    M2["So sánh Thực tế vs. Budget (Cảnh báo vượt)"]
  end
  N5 --> M1
  N2 --> M2
```

---

## 4. Master Data & Field List

| Entity | Field | Meaning | Mandatory | Validation | Legal Source |
|---|---|---|---|---|---|
| **Cost Centre** | `cc_code`, `name`, `parent_cc` | Trung tâm chi phí / Phòng ban | Yes (nếu dùng) | Không trùng mã trong cùng *company* | Management View |
| **Project / Contract** | `job_code`, `customer_id`, `start_date`, `end_date`, `status` | Mã dự án / hợp đồng dịch vụ | Yes (nếu tính giá thành) | Trạng thái: *Active / Completed / Closed* | TT 99/2025 `[VERIFY]`, TT 133/2016 `[VERIFY]` |
| **Overhead Rule** | `rule_code`, `source_account`, `allocation_basis` | Quy tắc phân bổ chi phí chung (theo DT / Nhân công / Tỷ lệ) | Yes | Tổng tỷ lệ phân bổ = 100% | TT 99/2025 `[VERIFY]` |
| **Budget** | `fiscal_year`, `period`, `cc_code`, `account_code`, `budget_amount` | Ngân sách theo kỳ, bộ phận, tài khoản | Conditional | `budget_amount >= 0` | Management View |

---

## 5. Business Rules & Calculations (Worked Examples in VND)

1. **Phân bổ Overhead & Tính giá vốn Hợp đồng dịch vụ (`BR-COST-001`):**
   - *Ví dụ:* Trong tháng 11, chi phí nhân công trực tiếp: Hợp đồng A = `60,000,000 VND`, Hợp đồng B = `40,000,000 VND`. Tổng chi phí quản lý chung cần phân bổ = `20,000,000 VND` (theo tiêu thức chi phí nhân công trực tiếp).
   - Hợp đồng A nhận: `20,000,000 × (60 / 100) = 12,000,000 VND` → Tổng giá thành A = `72,000,000 VND`.
   - Hợp đồng B nhận: `20,000,000 × (40 / 100) = 8,000,000 VND` → Tổng giá thành B = `48,000,000 VND`.
   - Nếu A đã nghiệm thu (doanh thu `100,000,000 VND`) → Kết chuyển `72,000,000 VND` sang giá vốn (`632`), lãi gộp = `28,000,000 VND` (28%). B chưa nghiệm thu → Treo `48,000,000 VND` trên WIP (`154`).
2. **Trading Margin (`BR-COST-002`):** `Gross Margin = Doanh thu thuần - Giá vốn hàng bán`; `Margin % = Gross Margin / Doanh thu thuần`.
3. **Budget vs. Actual (`BR-COST-003`):** `Variance = Actual - Budget`. Cảnh báo khi `Actual > Budget` theo ngưỡng cấu hình (ví dụ $\ge 90\%$ cảnh báo vàng, $> 100\%$ cảnh báo đỏ).

---

## 6. Journal Entry Matrix (Circular 99/2025 vs. Circular 133/2016)

| Event | Debit | Credit | Amount Basis | VAT / CIT Effect | Source Document | TT 133/2016 Difference |
|---|---|---|---|---|---|---|
| **Tập hợp chi phí dịch vụ dở dang** | TK 154 `[VERIFY]` | TK 622 / 627 (hoặc chi phí trực tiếp) `[VERIFY]` | Chi phí trực tiếp + Overhead phân bổ | Chưa tính chi phí được trừ CIT đến khi ghi nhận DT tương ứng | Bảng tập hợp chi phí & phân bổ | TT 133 tập hợp thẳng vào TK 154 `[VERIFY]` |
| **Nghiệm thu kết chuyển giá vốn dịch vụ** | TK 632 `[VERIFY]` | TK 154 `[VERIFY]` | Tổng giá thành hợp đồng nghiệm thu | Chi phí được trừ CIT tương ứng doanh thu ghi nhận | Biên bản nghiệm thu + Phiếu kết chuyển | Tương tự |

---

## 7. Tax Impact & Return Mapping

- **CIT (Nguyên tắc phù hợp - Matching Principle):** Chi phí của hợp đồng dịch vụ chưa nghiệm thu/chưa ghi nhận doanh thu **phải** treo trên WIP (`154`), không được kết chuyển vào chi phí được trừ CIT trong kỳ `[VERIFY: Luật Thuế TNDN hiện hành]`.

---

## 8. Vouchers, Ledgers, Reports & Printed Forms

- **Vouchers:** Bảng phân bổ chi phí chung, Phiếu kết chuyển giá thành dịch vụ.
- **Ledgers & Reports:** Sổ chi tiết TK 154 theo từng Dự án/Hợp đồng, Báo cáo Lợi nhuận theo Hợp đồng (*Contract Profitability*), Báo cáo Phân tích Biên lợi nhuận Thương mại (*Trading Margin*), Báo cáo *Budget vs. Actual*.

---

## 9. Integrations & Import/Export

- **Import:** Import bảng ngân sách (*Budget*) từ Excel theo năm tài chính.
- **Export:** Xuất toàn bộ báo cáo *Profitability*, *Trading Margin*, *Budget vs. Actual* ra Excel/PDF cho *Client Director*.

---

## 10. Controls, Audit Trail, Period-Lock Behaviour

- **Allocation Completeness:** Tổng chi phí phân bổ ra các đối tượng phải bằng đúng 100% chi phí đầu vào cần phân bổ (chênh lệch làm tròn = 0).
- **Period-Lock:** Kỳ đã khóa chặn chạy lại phân bổ *Overhead* hoặc kết chuyển WIP trong kỳ đó.

---

## 11. Requirements & Acceptance Criteria

- **BR-COST-001 (MUST):** Hệ thống **MUST** hỗ trợ tập hợp chi phí theo *Project/Contract* và phân bổ *Overhead* theo tiêu thức cấu hình với tổng tỷ lệ = 100%.
  - *AC:* **Given** chi phí chung `20,000,000 VND` phân bổ theo chi phí nhân công (`60M` và `40M`), **When** chạy phân bổ, **Then** tổng chi phí phân bổ vào 2 hợp đồng đúng `20,000,000 VND` (`12M` và `8M`).
- **BR-COST-002 (MUST):** Hệ thống **MUST** cung cấp báo cáo *Budget vs. Actual* và cảnh báo khi chi phí thực tế vượt ngân sách.
  - *AC (Boundary):* **Given** ngân sách Marketing tháng 11 là `50,000,000 VND`, thực tế đã *Post* `52,000,000 VND`, **When** xem báo cáo, **Then** hiển thị `Variance = +2,000,000 VND (+4%)` kèm cảnh báo vượt ngân sách.

---

## 12. Open Questions & `[VERIFY]` Items

- `[VERIFY]` Khác biệt hạch toán chi phí sản xuất/dịch vụ qua TK `621/622/627` (TT 99/2025) so với hạch toán thẳng vào TK `154` (TT 133/2016).
- **Open Question:** *Client* có yêu cầu **chặn cứng** không cho *Post* chi phí nếu vượt *Budget*, hay chỉ **cảnh báo**?
