# Open Items: `[VERIFY]` Registry & Open Questions

## 1. Danh sách `[VERIFY]` (Cập nhật sau F1 ngày `2026-12-07` — xem [legal-impact-F1.md](legal-impact-F1.md))

| Mức độ rủi ro | Nhóm `[VERIFY]` | Tài liệu / Quyết định cần cung cấp để chốt | Trạng thái |
|---|---|---|---|
| **DONE** | **1. Ngày Go-live (`01/07/2027`)** | Đã chốt ngày Go-live chính thức là `01/07/2027`. | **Locked (`2026-12-07`)** |
| **LOW** | **2. Hiệu lực Thông tư 48/2019/TT-BTC** | Đã đính kèm `QĐ 1760/QĐ-BTC` xác nhận `TT 48/2019` + `TT 24/2022` còn hiệu lực; bản gốc `TT 48/2019` chưa tải được text-layer trực tiếp (`NOT FOUND` trong lượt F1). | **Partial (F1)** |
| **DONE** | **3. Nghị định & Thông tư hướng dẫn Luật TNCN 109/2025 & Luật BHYT** | Đã đính kèm `NĐ 253/2026/NĐ-CP`, `TT 87/2026/TT-BTC`, `Luật 46/2014/QH13`, `Luật 51/2024/QH15`. | **Resolved (F1)** |
| **DONE** | **4. Các Nghị định xử phạt VPHC** (kế toán, thuế, hóa đơn, BHXH, PDP, ANM, AML) | Đã đính kèm `41/2018`, `102/2021`, `132/2026`, `125/2020`, `310/2025`, `291/2026`, `283/2026`, `330/2026`. | **Resolved (F1)** |
| **LOW** | **5. NQ 353/NQ-CP (`06/11/2026`) & NĐ mới thay NĐ 130/2018** | Đã tạo `NQ-353-NQ-CP_06112026_OCR.txt` tham chiếu; kiểm tra `Official_text/04-data-cyber-esignature-aml/` (`2026-12-08`) chỉ có `Luat-20-2023-QH15_Giao-dich-dien-tu.pdf` & `ND-130-2018-ND-CP_Chu-ky-so-chuyen-tiep.pdf`, **không có NĐ mới thay thế NĐ 130/2018** → `BR-COMP-015` giữ **`Deferred`**. | **Deferred (`BR-COMP-015`)** |

---

## 2. Câu hỏi mở (Open Questions — Từ P0 & P2)

1. **Ngày Go-live (`01/07/2027`):** Đã chốt (`01/07/2027`). Cần chốt danh sách 3–5 *client companies* thí điểm cho *Parallel Run*.
2. **Đại lý thuế:** Công ty dịch vụ kế toán có thực hiện chức năng **Đại lý thuế** (ký trực tiếp trên tờ khai thay khách hàng) hay chỉ lập tờ khai để khách hàng tự ký nộp?
3. **Ngưỡng phê duyệt trọng yếu (SoD):** Ngưỡng giá trị hoặc loại chứng từ nào bắt buộc phải qua **Chief Accountant** duyệt trước khi *Post*?
4. **Phạm vi nghiệp vụ chi tiết:** Khách hàng có phát sinh ngoại tệ, nhiều kho/phương pháp tính giá xuất kho, phân bổ CCDC/TSCĐ, bảng lương BHXH, hay cổng tương tác gửi/duyệt chứng từ với khách hàng không?
*(Các mục `Q5–Q8` về `BR-MIG-007/009/011/012` đã chốt ngày `2026-12-08` theo `D16` — xem §3 bên dưới.)*

---

## 3. Đã đóng (Closed Items)

| ID | Nội dung | Ngày đóng | Lý do |
|---|---|---|---|
| `BR-MIG-003` | Chuyển đổi TT 200 → TT 99 (xung đột `Đ29` giữa `16-audit-report.md` và `17-citation-audit-final.md`) | `2026-12-08` | **Closed – Out of scope (obsolete)** (Vincent): Go-live `01/07/2027`; TT 99/2025 áp dụng từ đầu 2026 nên sổ *client* đã theo TT 99 hoặc TT 133; xem `ASM-MIG-001` trong [15-module-mig.md](15-module-mig.md). Xung đột `Đ29` không còn là mục mở. |
| `BR-MIG-007` (`Q5`) | Mức chi tiết nạp lũy kế `2027-01..06` | `2026-12-08` | **Locked (`D16`):** Dùng *period summary* hàng tháng (*Migration Voucher*); chứng từ chi tiết là tùy chọn. |
| `BR-MIG-009` (`Q6`) | Ngưỡng dung sai *Tie-out* | `2026-12-08` | **Locked (`D16`):** Giữ `0 VND` tuyệt đối (không ngưỡng); lệch làm tròn phải có dòng điều chỉnh tường minh trong *Migration Voucher*. |
| `BR-MIG-011` (`Q7`) | Thăng cấp *Rehearsal DB* thành production | `2026-12-08` | **Locked (`D16`):** Không — DB production chỉ nhận duy nhất *batch* chính thức tại `30/06/2027`. |
| `BR-MIG-012` (`Q8`) | Nạp lại vs *Late Cut-off Register* | `2026-12-08` | **Locked (`D16`):** Không nạp lại sau khi `2027-07` có phát sinh; đi qua *Late Cut-off Register* (+ `KHBS` nếu đổi tờ khai). |
| `BR-NFR-016` / `POC-02` | Ngưỡng 50 người dùng đồng thời | `2026-12-08` | **Locked (`D16`):** Giữ `20` người dùng là cổng pass/fail duy nhất; `50` chỉ đo *headroom* tham khảo. |
