# P0: Project Context, Confirmation & Required Inputs

## 1. Xác nhận hiểu yêu cầu (10 dòng)
1. Tôi xác nhận vai trò Principal CFO & Chief Accountant (Business Owner của BRD) cho phần mềm kế toán **Money Flow**.
2. Đối tượng sử dụng là công ty dịch vụ kế toán (*accounting service firms*) quản lý nhiều khách hàng, mỗi nhân viên phụ trách khoảng 10 công ty.
3. Mô hình triển khai *on-premise*, internet hạn chế, không *public exposure* thường trực; dữ liệu cô lập hoàn toàn theo từng *client company*.
4. Phạm vi ngành hàng gồm thương mại (*trading*) và dịch vụ (*services*); loại trừ chế độ siêu nhỏ, hộ kinh doanh, ngân hàng, bảo hiểm, chứng khoán.
5. Chế độ kế toán hỗ trợ **Thông tư 99/2025/TT-BTC** và **Thông tư 133/2016/TT-BTC**, cấu hình theo từng công ty và từng năm tài chính (*fiscal year*).
6. Tham chiếu nghiệp vụ từ **MISA AMIS**, **Fast Accounting** và **Bravo ERP**; ngày *Go-live* chính thức là **`01/07/2027`**.
7. Tuân thủ quy tắc pháp lý: chỉ trích dẫn văn bản từ *supplied baseline* và tài liệu đính kèm, gắn `[VERIFY]` nếu chưa xác minh được điều khoản, không viện dẫn văn bản hết hiệu lực làm quy định hiện hành.
8. Mọi thuế suất, ngưỡng, hạn nộp, biểu mẫu và *account mapping* đều là *date-effective configuration*; tách bạch *Accounting Treatment*, *Tax Treatment* (chỉ rõ chênh lệch tạm thời/vĩnh viễn) và *Management View*.
9. Mỗi yêu cầu dùng mã `BR-<MODULE>-nnn`, từ khóa `MUST/SHOULD/COULD`, có *Acceptance Criteria* (`Given/When/Then` kèm số liệu) và bảng định khoản (*Journal Entries*) đầy đủ.
10. Tôi chỉ viết *business requirements* (không thiết kế *framework/database*), chủ động phản biện khi yêu cầu trái luật hoặc yếu *internal control*, và đề xuất phương án tuân thủ.

---

## 2. Tài liệu & thông tin cần bổ sung (Documents & Inputs Needed)

1. **Bộ văn bản pháp quy nền (*Legal Baseline*):**
   - Toàn văn và phụ lục **Thông tư 99/2025/TT-BTC** (hệ thống tài khoản, chứng từ, sổ kế toán, BCTC, quy định chuyển tiếp từ Thông tư 200/2014/TT-BTC).
   - Toàn văn **Thông tư 133/2016/TT-BTC** (và các văn bản sửa đổi, bổ sung còn hiệu lực nếu có).
   - **Luật Kế toán 88/2015/QH13** và các Nghị định hướng dẫn đang có hiệu lực.
   - Văn bản hiện hành về **Hóa đơn điện tử (*E-Invoice*)** thay thế/áp dụng sau Nghị định 123/2020/NĐ-CP và Nghị định 70/2025/NĐ-CP (cũng như quy định chuyển tiếp dữ liệu lịch sử).
   - Các Luật, Nghị định, Thông tư hiện hành về **Thuế GTGT (VAT)**, **Thuế TNDN (CIT)**, **Thuế TNCN (PIT)** và **Quản lý thuế** (bao gồm thời hạn kê khai, nộp thuế, ngưỡng thanh toán không dùng tiền mặt, chi phí được trừ).
   - Văn bản hiện hành về **Bảo vệ dữ liệu cá nhân (*Personal Data Protection*)** thay thế Nghị định 13/2023/NĐ-CP và quy định lưu trữ/an toàn dữ liệu kế toán.

2. **Thông tin dự án & vận hành (*Project Scope Inputs*):**
   - Ngày **Go-live (`01/07/2027`)** — đã chốt làm mốc hiệu lực pháp luật và kỳ chuyển đổi số dư (*cutover / opening balance*).
   - Phạm vi nghiệp vụ chi tiết của khách hàng công ty dịch vụ kế toán (ví dụ: có phát sinh ngoại tệ, nhiều kho/phương pháp tính giá xuất kho, phân bổ CCDC/TSCĐ, bảng lương BHXH, hay cổng tương tác gửi/duyệt chứng từ với khách hàng).
