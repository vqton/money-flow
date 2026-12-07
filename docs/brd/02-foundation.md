# BUSINESS REQUIREMENTS DOCUMENT (BRD) — MONEY FLOW (CHƯƠNG 1–6)

---

## Chương 1: Executive Summary & Business Case

### 1.1. Bối cảnh & Vấn đề (Problem Statement)
Các công ty dịch vụ kế toán (*accounting service firms*) tại Việt Nam thường quản lý đồng thời hàng chục đến hàng trăm *client companies* thuộc ngành thương mại (*trading*) và dịch vụ (*services*), trong đó mỗi nhân viên phụ trách trung bình **~10 công ty**. Việc vận hành trên các phần mềm kế toán truyền thống hoặc file rời rạc gây ra 4 nhóm vấn đề cốt lõi:
1. **Rủi ro rò rỉ & nhầm lẫn dữ liệu chéo (*Cross-tenant risk*):** Chuyển đổi qua lại giữa nhiều công ty dễ dẫn đến hạch toán nhầm công ty, lộ thông tin tài chính/thuế giữa các khách hàng.
2. **Độ trễ tuân thủ & chuyển đổi chế độ kế toán:** Doanh nghiệp khách hàng có thể áp dụng **Thông tư 99/2025/TT-BTC** hoặc **Thông tư 133/2016/TT-BTC** theo từng năm tài chính, đồng thời thuế suất, ngưỡng, biểu mẫu thay đổi theo thời gian. Việc *hard-code* quy tắc gây sai sót khi quyết toán.
3. **Thiếu tách bạch Kế toán – Thuế – Quản trị:** Khó theo dõi đồng thời *Accounting Treatment*, *Tax Treatment* (chênh lệch tạm thời/vĩnh viễn) và *Management View*, dẫn đến bị động khi thanh tra thuế hoặc kiểm toán.
4. **Hạn chế hạ tầng *on-premise*:** Môi trường văn phòng có internet hạn chế, không *public exposure* thường trực đòi hỏi phần mềm phải vận hành ổn định nội bộ, sao lưu an toàn và có *audit trail* chống sửa/xóa.

### 1.2. Mục tiêu dự án (Business Goals)
- **G1 — Cô lập đa khách hàng (*Multi-tenant Isolation*):** Mỗi *client company* là một không gian dữ liệu độc lập; nhân viên chỉ truy cập được đúng danh sách công ty được phân công.
- **G2 — Tuân thủ kép & linh hoạt theo thời gian:** Hỗ trợ **TT 99/2025** và **TT 133/2016** theo từng công ty và từng *fiscal year*; mọi thuế suất, ngưỡng, hạn nộp, biểu mẫu là *date-effective configuration*.
- **G3 — Kiểm soát nội bộ chuẩn kiểm toán:** Áp dụng *Segregation of Duties (SoD)* (lập – soát xét – phê duyệt), *period lock* bất biến, không xóa vật lý chứng từ (*non-destructive voiding*).
- **G4 — Nâng cao năng suất công ty dịch vụ kế toán:** Chuẩn hóa quy trình *Record-to-Report (R2R)*, *Procure-to-Pay (P2P)*, *Order-to-Cash (O2C)*, *Tax Cycle* và *Month/Year-end Close* để 1 nhân viên xử lý hiệu quả ~10 khách hàng.

### 1.3. Chỉ số đo lường thành công (Measurable Success Metrics)
| Mã KPI | Chỉ số | Mục tiêu (Target) | Cách đo lường |
|---|---|---|---|
| **KPI-01** | Tỷ lệ rò rỉ/nhầm lẫn dữ liệu chéo *tenant* | **0 sự cố** | Audit log & kết quả kiểm thử phân quyền |
| **KPI-02** | Thời gian lập BCTC & khóa sổ tháng/năm | Giảm **30%–40%** so với *baseline* hiện tại | Đo thời gian trung bình trên 10 *client companies* |
| **KPI-03** | Sai lệch *Debit/Credit* hoặc sửa chứng từ kỳ đã khóa | **0 trường hợp** | Kiểm tra tự động bất biến kỳ kế toán |
| **KPI-04** | Thời gian chuẩn bị hồ sơ giải trình thuế/kiểm toán | Giảm **50%** | Thời gian truy xuất *voucher + attachment + audit log* |
| **KPI-05** | Tỷ lệ nhân viên phụ trách thành công ≥ 10 *clients* | **≥ 90%** nhân viên đạt định mức | Báo cáo năng suất theo *firm* sau Go-live 3 tháng |

### 1.4. Giả định ROI (ROI Assumptions)
- **Tiết kiệm chi phí nhân sự:** Tăng năng suất xử lý từ ~6–7 lên ~10 *clients*/nhân viên giúp giảm chi phí nhân công trên mỗi *client* khoảng **25%–30%**.
- **Giảm rủi ro phạt thuế & mất khách hàng:** Hạn chế sai sót kê khai, trễ hạn nộp và mất chứng từ gốc giúp giảm thiểu chi phí phạt hành chính `[VERIFY: mức phạt cụ thể]` và tăng tỷ lệ giữ chân khách hàng.
- **Tối ưu chi phí hạ tầng:** Triển khai *on-premise* tận dụng máy chủ nội bộ sẵn có, không phát sinh phí *cloud* định kỳ theo dung lượng lớn.

---

## Chương 2: Scope & Phased Roadmap

### 2.1. Phạm vi dự án (Scope)

| Trong phạm vi (In Scope) | Ngoài phạm vi (Out of Scope) | Giai đoạn sau (Later / Watch Items) |
|---|---|---|
| - Quản lý đa công ty (*one client = one company*) cô lập dữ liệu.<br>- Chế độ **TT 99/2025** & **TT 133/2016** chọn theo công ty & năm tài chính.<br>- Ngành **Thương mại (Trading)** & **Dịch vụ (Services)**.<br>- Chu trình: *R2R, P2P, O2C, Tax Cycle, Month/Year-end Close*.<br>- Tách bạch *Accounting / Tax / Management View*.<br>- *Date-effective configuration* cho thuế, ngưỡng, hạn nộp, biểu mẫu.<br>- *On-premise*, *offline-first* khi internet hạn chế, *backup/restore* có kiểm soát.<br>- *Audit trail*, *SoD*, đính kèm chứng từ/XML hóa đơn. | - Chế độ kế toán hộ kinh doanh, doanh nghiệp siêu nhỏ.<br>- Ngành ngân hàng, bảo hiểm, chứng khoán.<br>- Giao dịch *public internet* thường trực / *SaaS multi-firm* mở rộng.<br>- Thiết kế *framework* hoặc *database* chi tiết. | - Cổng tương tác trực tuyến (*Client Portal*) cho Giám đốc khách hàng duyệt chứng từ từ xa (khi hạ tầng mạng cho phép).<br>- Tự động đồng bộ trực tiếp API hóa đơn điện tử / CQT khi có kết nối internet ổn định.<br>- Tích hợp chữ ký số *USB Token / HSM* trực tiếp trên giao diện ký hàng loạt. |

### 2.2. Lộ trình triển khai theo giai đoạn (Phased Roadmap & Exit Criteria)

| Giai đoạn | Mục tiêu chính | Điều kiện nghiệm thu (Exit Criteria) |
|---|---|---|
| **Phase 1: Core Ledger & Multi-Tenant Foundation** | Cô lập *company*, phân quyền *RBAC/SoD*, *Chart of Accounts* (TT 99/2025 & TT 133/2016), *R2R*, *Period Lock*, *Audit Trail*, *Backup/Restore*. | - 100% kiểm thử cô lập *tenant* đạt chuẩn (0 rò rỉ).<br>- 100% bút toán đảm bảo cân bằng `Debit = Credit > 0`, không xóa vật lý.<br>- Khóa kỳ chặn thành công mọi thao tác sửa/hủy. |
| **Phase 2: Trading, Services & Tax Cycle** | *P2P*, *O2C*, kho hàng thương mại, TSCĐ/CCDC, lương/BHXH, *Tax Cycle* (VAT, CIT, PIT, FCT nếu có), tách bạch *Accounting vs. Tax*. | - Đối chiếu khớp 100% giữa Sổ cái và Tờ khai VAT/CIT/PIT trên bộ dữ liệu mẫu.<br>- *Date-effective configuration* xử lý đúng giao dịch *straddle-date*. |
| **Phase 3: Cutover, UAT & Go-Live (`01/07/2027`)** | Chuyển đổi số dư đầu kỳ (*opening balance*), chạy song song (*parallel run*) với MISA/Fast/Bravo, đào tạo nhân sự, *Go-live* ngày `01/07/2027`. | - Số dư đầu kỳ khớp 100% biên bản bàn giao.<br>- Kết quả *UAT* được *Firm Owner*, *Chief Accountant* và *Auditor* ký duyệt.<br>- Diễn tập *Restore* thành công 100%. |

---

## Chương 3: Stakeholders & Personas

| Persona | Vai trò & Trách nhiệm chính | Mục tiêu sử dụng Money Flow | Nỗi đau hiện tại (Pain Points) |
|---|---|---|---|
| **1. Firm Owner** | Chủ công ty dịch vụ kế toán; chịu trách nhiệm pháp lý, hợp đồng và biên lợi nhuận. | Theo dõi năng suất nhân viên (~10 *clients*/người), tiến độ nộp thuế, rủi ro tuân thủ. | Thiếu cái nhìn tổng thể tiến độ các *clients*; lo ngại nhân viên nghỉ việc mang theo dữ liệu hoặc làm sai bị phạt. |
| **2. Chief Accountant** | Kế toán trưởng / Người soát xét cấp cao; chịu trách nhiệm chuyên môn và ký/duyệt BCTC. | Soát xét bút toán, kiểm tra chênh lệch *Accounting vs. Tax*, phê duyệt khóa sổ. | Mất nhiều thời gian kiểm tra thủ công từng file của nhân viên; khó phát hiện sửa đổi ngầm sau khi đã kiểm tra. |
| **3. Client-facing Accountant** | Kế toán viên phụ trách trực tiếp ~10 *client companies*. | Hạch toán nhanh *P2P/O2C/R2R*, lập tờ khai thuế, giải trình với khách hàng. | Phải mở/đóng nhiều phần mềm/dữ liệu rời rạc; dễ nhầm lẫn quy định giữa công ty áp dụng TT 99/2025 và TT 133/2016. |
| **4. Junior Data Entry** | Nhân sự nhập liệu chứng từ đầu vào/đầu ra dưới sự giám sát. | Nhập nhanh hóa đơn, chứng từ ngân hàng, đính kèm file gốc. | Dễ nhập sai tài khoản hoặc sai kỳ; cần cơ chế *Draft* để người có thẩm quyền duyệt trước khi ghi sổ chính thức. |
| **5. Client Director** | Giám đốc doanh nghiệp khách hàng (người tiêu thụ báo cáo). | Nhận BCTC, báo cáo quản trị (*Management View*), số thuế phải nộp kịp thời. | Khó hiểu số liệu kế toán thuần túy; cần biết lãi/lỗ thực tế và dòng tiền phải nộp thuế. |
| **6. Auditor** | Kiểm toán viên độc lập / Kiểm soát chất lượng. | Kiểm tra tính toàn vẹn sổ sách, *audit trail*, chứng từ gốc và sự tuân thủ chế độ kế toán. | Thiếu dấu vết lịch sử sửa/hủy chứng từ; khó truy xuất nhanh chứng từ đính kèm theo từng bút toán. |
| **7. Tax Officer** *(Consumer of output)* | Cán bộ thuế tiếp nhận tờ khai, BCTC và hồ sơ thanh tra/kiểm tra thuế. | Nhận tờ khai, BCTC, sổ chi tiết và chứng từ giải trình nhất quán, đúng chuẩn. | Số liệu giữa BCTC và tờ khai thuế không khớp hoặc thiếu bảng giải trình chênh lệch. |
| **8. System Admin** | Quản trị hệ thống *on-premise*. | Cài đặt, phân quyền truy cập, cấu hình *backup/restore*, giám sát an toàn hệ thống. | Phải xử lý sự cố mạng nội bộ, phân quyền thủ công dễ sai sót, lo ngại mất dữ liệu khi hỏng phần cứng. |

---

## Chương 4: As-Is & To-Be Processes (Mermaid Swimlanes)

### 4.1. Record-to-Report (R2R)
**As-Is:** Nhân viên nhập liệu rời rạc trên nhiều file/phần mềm, tự sửa trực tiếp khi sai, gửi file Excel cho Kế toán trưởng soát xét qua email/chat.  
**To-Be:**
```mermaid
flowchart LR
  subgraph S1["Junior / Client-facing Accountant"]
    A1["Lập chứng từ (Draft)"] --> A2["Đính kèm chứng từ gốc"]
  end
  subgraph S2["System (Money Flow)"]
    B1["Kiểm tra cân bằng Debit=Credit & Period Lock"]
    B2["Ghi sổ chính thức (Posted) & Audit Log"]
    B3["Tách Accounting / Tax / Management View"]
  end
  subgraph S3["Chief Accountant"]
    C1["Soát xét & Phê duyệt"]
    C2["Duyệt BCTC & Khóa kỳ"]
  end
  A2 --> B1 --> C1 --> B2 --> B3 --> C2
```

### 4.2. Procure-to-Pay (P2P)
**As-Is:** Hóa đơn đầu vào lưu rải rác; kiểm tra điều kiện thanh toán không dùng tiền mặt thủ công; dễ hạch toán nhầm thuế GTGT được khấu trừ.  
**To-Be:**
```mermaid
flowchart LR
  subgraph S1["Client-facing Accountant"]
    P1["Nhận hóa đơn đầu vào (XML/PDF)"] --> P2["Hạch toán mua hàng / chi phí"]
  end
  subgraph S2["System (Money Flow)"]
    P3["Kiểm tra ngưỡng thanh toán không dùng tiền mặt"]
    P4["Ghi nhận công nợ 331 & VAT 133 (nếu đủ ĐK)"]
    P5["Cảnh báo nếu thiếu chứng từ ngân hàng"]
  end
  subgraph S3["Chief Accountant"]
    P6["Duyệt chi & đối chiếu công nợ"]
  end
  P2 --> P3 --> P4 --> P5 --> P6
```

### 4.3. Order-to-Cash (O2C)
**As-Is:** Xuất hóa đơn và ghi nhận doanh thu tách rời; khi có chiết khấu/hàng bán trả lại dễ lệch giữa doanh thu kế toán và doanh thu tính thuế.  
**To-Be:**
```mermaid
flowchart LR
  subgraph S1["Client-facing Accountant"]
    O1["Lập chứng từ bán hàng & gắn invoice_ref"] --> O2["Ghi nhận thu tiền / công nợ 131"]
  end
  subgraph S2["System (Money Flow)"]
    O3["Ghi nhận Doanh thu & VAT đầu ra 3331"]
    O4["Cập nhật giá vốn (nếu Trading) & công nợ"]
  end
  subgraph S3["Client Director / Chief Accountant"]
    O5["Theo dõi tuổi nợ & dòng tiền"]
  end
  O1 --> O3 --> O4 --> O2 --> O5
```

### 4.4. Tax Cycle (VAT, CIT, PIT, FCT)
**As-Is:** Cuối kỳ xuất dữ liệu ra Excel để lập tờ khai; chỉnh sửa tay trên tờ khai dẫn đến lệch sổ sách kế toán.  
**To-Be:**
```mermaid
flowchart LR
  subgraph S1["Client-facing Accountant"]
    T1["Tổng hợp dữ liệu thuế theo kỳ"] --> T2["Rà soát chênh lệch tạm thời / vĩnh viễn"]
  end
  subgraph S2["System (Money Flow)"]
    T3["Áp dụng date-effective tax rules"]
    T4["Xuất bảng kê & số liệu tờ khai"]
    T5["Khóa kỳ khai thuế sau khi nộp"]
  end
  subgraph S3["Chief Accountant & Tax Officer"]
    T6["Duyệt hồ sơ & nộp thuế"] --> T7["Lưu trữ hồ sơ giải trình"]
  end
  T1 --> T3 --> T2 --> T4 --> T6 --> T5 --> T7
```

### 4.5. Month-End & Year-End Close
**As-Is:** Khóa sổ bằng thỏa thuận miệng; nhân viên vẫn có thể quay lại sửa chứng từ tháng cũ làm thay đổi số dư đã báo cáo.  
**To-Be:**
```mermaid
flowchart LR
  subgraph S1["Client-facing Accountant"]
    M1["Chạy phân bổ, khấu hao, đánh giá lại FX"] --> M2["Đề nghị khóa kỳ"]
  end
  subgraph S2["Chief Accountant"]
    M3["Soát xét Bảng CĐPS & đối chiếu thuế"] --> M4["Phê duyệt khóa kỳ / Kết chuyển cuối năm"]
  end
  subgraph S3["System (Money Flow)"]
    M5["Tạo bút toán kết chuyển tự động"]
    M6["Bật Period Lock (bất biến) & ghi Audit Log"]
  end
  M1 --> M2 --> M3 --> M4 --> M5 --> M6
```

---

## Chương 5: RACI & Segregation of Duties (SoD) Matrix

*Quy ước: **R** = Responsible (Thực hiện), **A** = Accountable (Chịu trách nhiệm cuối), **C** = Consulted (Tham vấn), **I** = Informed (Được thông báo).*

| Hoạt động / Quy trình | Firm Owner | Chief Accountant | Client-facing Accountant | Junior Data Entry | Client Director | Auditor | System Admin |
|---|---|---|---|---|---|---|---|
| Cấu hình *Company*, chế độ kế toán (TT 99 / TT 133) & *Fiscal Year* | I | **A** | **R** | - | C | I | **R** *(hạ tầng)* |
| Phân quyền nhân viên vào từng *Client Company* | **A** | C | I | - | - | I | **R** |
| Nhập liệu chứng từ (*Draft*) & đính kèm hồ sơ | - | I | **R/A** | **R** | - | I | - |
| Phê duyệt ghi sổ (*Post*) / Hủy (*Void*) chứng từ | - | **A** | **R** *(trong hạn mức)* | - *(Cấm)* | - | I | - |
| Lập tờ khai thuế (VAT, CIT, PIT, FCT) | I | **A** | **R** | - | I | I | - |
| Khóa kỳ (*Period Close*) & Mở lại kỳ (*Period Reopen*) | I | **R/A** | C | - *(Cấm)* | I | I | - |
| Lập & phát hành BCTC + Báo cáo quản trị | I | **A** | **R** | - | **I** | **C/I** | - |
| Sao lưu (*Backup*) & Khôi phục (*Restore*) dữ liệu | **A** | C | - | - | - | I | **R** |

**Nguyên tắc Segregation of Duties (SoD) bắt buộc:**
1. **Junior Data Entry** chỉ được tạo *Draft*, **không** được tự duyệt *Post*, *Void*, hoặc *Close/Reopen Period*.
2. Người lập chứng từ (*Preparer*) **không** được tự phê duyệt (*Approver*) các giao dịch trọng yếu hoặc thao tác *Period Reopen* `[VERIFY: ngưỡng trọng yếu do Firm Owner/Chief Accountant quy định]`.
3. **System Admin** quản trị hạ tầng và *backup/restore*, **không** được quyền tạo/sửa/hủy bút toán kế toán.

---

## Chương 6: Constraints, Assumptions, Risks & Glossary

### 6.1. Ràng buộc (Constraints)
- **Hạ tầng:** Triển khai *on-premise*, internet hạn chế, không *public exposure* thường trực.
- **Dữ liệu:** Cô lập tuyệt đối theo *client company*; không dùng kiểu số thực (`float`) cho tiền tệ; không xóa vật lý chứng từ đã ghi sổ.
- **Pháp lý:** Chỉ áp dụng văn bản hiện hành; mọi thuế suất/ngưỡng/biểu mẫu phải là *date-effective configuration*.

### 6.2. Giả định (Assumptions) & Câu hỏi mở (Open Questions)
- **A1:** Mỗi nhân viên phụ trách ~10 *clients* và có thể kiêm nhiệm vai trò khác nhau ở các *clients* khác nhau (ví dụ: *Preparer* ở công ty A, nhưng chỉ xem ở công ty B).
- **A2:** Ngày **Go-live (`01/07/2027`)** đã được chốt làm mốc hiệu lực pháp luật và *Cutover*; bộ văn bản *legal baseline* (42 văn bản) đã được đối chiếu.
- **Open Question 1:** Công ty dịch vụ kế toán có thực hiện chức năng **Đại lý thuế** (ký trực tiếp trên tờ khai thay khách hàng) hay chỉ lập tờ khai để khách hàng tự ký nộp?
- **Open Question 2:** Ngưỡng giá trị hoặc loại chứng từ nào bắt buộc phải qua **Chief Accountant** duyệt trước khi *Post*?

### 6.3. Quản lý rủi ro (Risk Register)
| ID | Rủi ro | Likelihood | Impact | Owner | Biện pháp giảm thiểu (Mitigation) |
|---|---|---|---|---|---|
| **RSK-01** | Rò rỉ dữ liệu chéo giữa các *client companies* | Low | **Critical** | System Admin & Firm Owner | Cô lập *tenant* ở tầng nghiệp vụ, phân quyền theo danh sách công ty được giao, kiểm thử xâm nhập/phân quyền trước Go-live. |
| **RSK-02** | Áp dụng sai thuế suất/biểu mẫu do chưa chốt *legal baseline* (`[VERIFY]`) | Medium | **Critical** | Chief Accountant | Cấu hình *date-effective* hoàn toàn, không *hard-code*; hoàn tất đối chiếu bộ văn bản trước Phase 2. |
| **RSK-03** | Mất dữ liệu *on-premise* do hỏng phần cứng/ransomware | Medium | **Critical** | System Admin | Sao lưu tự động định kỳ + lưu trữ ngoại tuyến (*offline backup*) + diễn tập *restore* hàng quý. |
| **RSK-04** | Nhân viên sửa số liệu sau khi đã nộp tờ khai/BCTC | Medium | **High** | Chief Accountant | Áp dụng *Period Lock* bắt buộc sau khi nộp thuế/khóa sổ; chỉ *Chief Accountant* được *Reopen* kèm lý do và *Audit Log*. |

### 6.4. Bảng thuật ngữ (Glossary VN / EN)
| Thuật ngữ Tiếng Anh | Thuật ngữ Tiếng Việt | Giải thích ngắn gọn trong Money Flow |
|---|---|---|
| **Accounting Regime** | Chế độ kế toán | Bộ quy định tài khoản, chứng từ, BCTC (TT 99/2025 hoặc TT 133/2016). |
| **Tenant / Client Company** | Công ty khách hàng | Một đơn vị kế toán độc lập được công ty dịch vụ kế toán quản lý. |
| **Date-effective Configuration** | Cấu hình hiệu lực theo ngày | Tham số (thuế suất, ngưỡng, biểu mẫu) gắn ngày bắt đầu/kết thúc hiệu lực. |
| **Straddle-date Transaction** | Giao dịch vắt ngang ngày chuyển đổi | Giao dịch có ngày phát sinh, hóa đơn, thanh toán nằm ở hai kỳ quy định khác nhau. |
| **Temporary / Permanent Difference** | Chênh lệch tạm thời / vĩnh viễn | Khoản khác biệt giữa lợi nhuận kế toán và thu nhập chịu thuế TNDN. |
| **Segregation of Duties (SoD)** | Phân tách nhiệm vụ | Nguyên tắc tách biệt người lập, người soát xét và người phê duyệt. |
| **Non-destructive Voiding** | Hủy chứng từ không xóa vật lý | Đánh dấu chứng từ `VOIDED` và lưu lý do, giữ nguyên dấu vết kiểm toán. |
| **Period Lock** | Khóa kỳ kế toán | Cơ chế chặn mọi thao tác thêm/sửa/hủy chứng từ trong kỳ đã đóng. |
