# LOOP: mở rộng demo data cho money-flow

Đọc docs/demo/AS_IS.md và docs/demo/PROGRESS.md (chưa có thì tạo từ Backlog) trước khi làm.
THINK - DO - CHECK. Không hỏi lại, trừ mục STOP. Không tự viết lại cái đã có.

## Gate
    cargo run --bin demo_gate
Exit 0 mới là PASS. Bắt đầu loop: chạy gate, phải PASS. FAIL thì việc đầu tiên là tìm nguyên nhân, chưa làm backlog.

## Mỗi vòng: đúng 1 mục backlog
1. THINK: lấy mục TODO đầu tiên. Đọc handler và migration liên quan, ghi vào PROGRESS.md:
   endpoint, payload, bút toán kỳ vọng, bất biến mới cần kiểm.
2. DO: mục 1-5 sửa code theo phần chi tiết; mục 6 trở đi thêm vào scripts/seed_demo.py, idempotency_key cố định. Thêm check vào CHECKS của src/bin/demo_gate.rs.
3. CHECK: chạy gate. Kiểm bằng SQL rằng chứng từ mới thật sự tồn tại.
4. FIX: tối đa 3 lần, sửa nguyên nhân gốc.
5. RECORD: cập nhật PROGRESS.md (DONE/BLOCKED, số chứng từ, kết quả gate), cập nhật bảng trong AS_IS.md, commit 1 mục = 1 commit.

## Backlog
| # | Mục | Điều kiện đạt |
|---|---|---|
| 1 | Biểu thuế TNCN 2026 (chi tiết A) | Test mốc bậc và kỳ 2025 đạt |
| 2 | Trần BHXH/BHYT theo ngày (B) | Kỳ 06/2026 = 46,8 triệu; 07/2026 = 50,6 triệu |
| 3 | Trần BHTN theo lương tối thiểu vùng (C) | Trần đúng theo vùng và năm |
| 4 | An toàn seed_demo_company (D) | Host không phải local thì thoát, không DROP |
| 5 | VAT mua/bán trong seed_demo_company (E) | Mua và bán laptop cùng 8%; TK 331 khớp sổ phụ |
| 6 | Trả hàng mua | Có RETURN_OUT, công nợ 331 và kho vẫn khớp |
| 7 | Huỷ và điều chỉnh chứng từ (void, adjust) | Có chứng từ đảo, sổ cái và sổ phụ vẫn khớp |
| 8 | Ngoại tệ: tỷ giá, đánh giá lại cuối kỳ | Có chênh lệch tỷ giá, kỳ vẫn đóng được |
| 9 | Thuế TNDN tạm tính | Có 8211/3334, sau kết chuyển 8211 hết số dư |
| 10 | Xây lắp và dịch vụ | Có dự án, chi phí, hợp đồng; WIP khớp 154 |
| 11 | Chứng từ đính kèm, hoá đơn XML giả | Upload/parse được, chỉ dữ liệu DEMO |
| 12 | Công ty demo thứ 2 theo TT133 | Gate chạy cả 2 công ty, đều PASS |
| 13 | Kiểm tra UI với demo data | Mỗi trang chính có dữ liệu; lỗi ghi BUGS.md |

## Chi tiết mục 1-5 (khảo sát trên 015fc63)

### A. Biểu thuế TNCN
- Chỗ sai: src/payroll/mod.rs, compute_progressive_pit vẫn 7 bậc cho mọi kỳ.
- Căn cứ: Luật 109/2025/QH15 Điều 9, áp dụng từ kỳ tính thuế 2026 (PDF trong docs/brd/Official_text/02-tax-einvoice).
- Từ 2026, theo tháng: đến 10 triệu 5%; 10-30: 10%; 30-60: 20%; 60-100: 30%; trên 100: 35%.
- Đến 2025: giữ 7 bậc cũ. Chọn biểu theo ngày cuối kỳ, đưa vào PayrollPolicy.
- Test: 10tr -> 500.000; 30tr -> 2.500.000; 60tr -> 8.500.000; 100tr -> 20.500.000; 110tr -> 24.000.000.
- Test cũ payroll_calculation_balances_zero_sum: PIT đúng là 310.000, net 27.590.000.
- NV-003 (gross 45tr, đóng BH 30tr, 2 phụ thuộc): PIT 895.000, hiện đang ra 1.342.500.

### B. Trần BHXH/BHYT
- Chỗ sai: migrations/control/0004, INSURANCE_BASE_REF_SALARY 2.340.000 để ngỏ.
- NĐ 161/2026/NĐ-CP: 2.530.000 từ 01/07/2026.
- Làm: migration control mới, đóng dòng cũ tại 30/06/2026, thêm dòng mới. Không đè dòng admin đã tự thêm.
- Sửa assert 46.800.000 của kỳ 31/12/2026 trong tests/policy_params_integration.rs thành 50.600.000.

### C. Trần BHTN
- Chỗ sai: calculate_employee_payroll_with_policy dùng chung insurance_cap cho BHTN.
- Đúng: 20 x lương tối thiểu vùng, cho cả phần người lao động và công ty.
- Vùng I / II / III / IV (đồng/tháng):
  - 01/07/2024-31/12/2025, NĐ 74/2024: 4.960.000 / 4.410.000 / 3.860.000 / 3.450.000
  - 2026, NĐ 293/2025: 5.310.000 / 4.730.000 / 4.140.000 / 3.700.000
  - từ 2027, NĐ 399/2026: 5.700.000 / 5.080.000 / 4.450.000 / 4.040.000
- Đối chiếu số 2024-2025 và 2027 với văn bản gốc trước khi ghi migration (repo có NĐ 293; chưa thấy đối chiếu cho 2 văn bản kia).
- App chưa lưu vùng: thêm migration client company_profile.wage_region (1..4), nhận tuỳ chọn khi activate, cập nhật openapi.
- Mặc định vùng 1 là giả định: ghi vào PROGRESS.md cho chủ dự án xác nhận.
- Test: với kỳ 2025, gross = đóng BH = 60tr, BH người lao động = 5.046.000.

### D. Seeder của repo
- src/bin/seed_demo_company.rs chạy DROP DATABASE ... WITH (FORCE) không kiểm tra host.
- Làm: đọc host bằng PgConnectOptions, chỉ cho 127.0.0.1, localhost, ::1.

### E. VAT
- Bút toán mua demo-pur-20261205 đang 10%: đổi 1331 thành 8.000.000, 331 và ar_ap_ledger thành 108.000.000.

### Chỉ ghi nhận, không tự sửa (BUGS.md)
- Bảng lương đã chạy không tính lại được: mỗi kỳ 1 payroll_runs, bảng bất biến. Kỳ đã tính sai cần chủ dự án quyết cách điều chỉnh.
- VAT_REDUCED_RATE (hết hạn 31/12/2026) được lưu nhưng code không dùng.
- seed_demo_company INSERT thẳng vào bảng, không qua API.

## Luật cứng
- Chỉ DB local demo. Gate xoá và tạo lại accounting_demo_control, accounting_client_0000000099.
- Ghi dữ liệu nghiệp vụ qua API, không INSERT/UPDATE thẳng.
- Dữ liệu giả, tiền tố DEMO. Tiền dùng Decimal/số nguyên.
- Không nới validation, không xoá hay làm yếu check để gate PASS.
- Sửa code app chỉ trong mục 1-5. Bug khác ghi BUGS.md.
- Không sửa migration đã có; cần thì thêm migration mới.
- Thuế suất theo ngày chứng từ. Không chắc quy định thì ghi BLOCKED, không đoán.
- Sau khi sửa Rust: cargo fmt --check, cargo test, cargo clippy --all-targets -- -D warnings.
- Mục 1-5 chạy thêm trên DB test trống: cargo test -- --include-ignored --test-threads=1.

## STOP
- Hết backlog (mọi mục DONE hoặc BLOCKED có lý do) và gate PASS.
- Một mục fail 3 lần: ghi BLOCKED, sang mục kế. 2 mục liên tiếp BLOCKED thì dừng.
- Cần push, xoá DB ngoài 2 DB demo, hoặc đổi nghiệp vụ kế toán: dừng và báo.
