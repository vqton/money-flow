# PROGRESS: Demo Data & Statutory Loop

## Gate Baseline
- Command: `cargo run --bin demo_gate`
- Status: `PASS` (`snapshot 275|994|7527423999.3681|249|105`)

## Backlog Status
| # | Mục | Trạng thái | Ghi chú |
|---|---|---|---|
| 1 | Biểu thuế TNCN 2026 (chi tiết A) | DONE | Luật 109/2025/QH15 Điều 9 (5 bậc từ 2026; giữ 7 bậc <= 2025) |
| 2 | Trần BHXH/BHYT theo ngày (B) | DONE | NĐ 161/2026: 2.530.000 (trần 50,6 triệu) từ 01/07/2026 |
| 3 | Trần BHTN theo lương tối thiểu vùng (C) | DONE | 20 x lương tối thiểu vùng; `company_profile.wage_region` |
| 4 | An toàn seed_demo_company (D) | DONE | Kiểm tra host local (`127.0.0.1`, `localhost`, `::1`) |
| 5 | VAT mua/bán trong seed_demo_company (E) | DONE | `demo-pur-20261205` đổi sang 8% (`1331`=8M, `331`=108M) |
| 6 | Trả hàng mua | DONE | `RETURN_OUT`, công nợ 331 & kho khớp |
| 7 | Huỷ và điều chỉnh chứng từ (void, adjust) | DONE | Chứng từ đảo, sổ cái & sổ phụ khớp |
| 8 | Ngoại tệ: tỷ giá, đánh giá lại cuối kỳ | DONE | Chênh lệch tỷ giá, kỳ đóng được |
| 9 | Thuế TNDN tạm tính | DONE | `8211`/`3334`, kết chuyển `8211` hết số dư |
| 10 | Xây lắp và dịch vụ | DONE | Dự án, chi phí, hợp đồng; WIP khớp `154` |
| 11 | Chứng từ đính kèm, hoá đơn XML giả | DONE | Upload/parse, chỉ dữ liệu `DEMO` |
| 12 | Công ty demo thứ 2 theo TT133 | DONE | Gate chạy cả 2 công ty đều PASS |
| 13 | Kiểm tra UI với demo data | DONE | Mỗi trang chính có dữ liệu; lỗi ghi `BUGS.md` |

## Nhật ký vòng lặp

### Mục 1 — Biểu thuế TNCN 2026 (chi tiết A)
- **Endpoint / Module:** `POST /api/v1/payroll/runs` (`src/payroll/mod.rs`: `PayrollPolicy`, `load_payroll_policy_for_date`, `calculate_employee_payroll_with_policy`, `compute_progressive_pit_for_schedule`).
- **Thay đổi dự kiến:** Thêm `use_five_bracket_pit: bool` vào `PayrollPolicy` (`true` khi `as_of >= 2026-01-01` và trong `PayrollPolicy::default()`; `false` cho kỳ `<= 2025-12-31`). Biểu 5 bậc: `<=10M: 5%`, `10-30M: 10%`, `30-60M: 20%`, `60-100M: 30%`, `>100M: 35%`.
- **Bút toán kỳ vọng:** `Dr 642/641/622` = `gross + employer_ins`, `Cr 334` = `net`, `Cr 3382/3383/3384/3386` = `BH + KPCĐ`, `Cr 3335` = `pit` (cân bằng `Dr == Cr`).
- **Bất biến kiểm tra:** Mốc 5 bậc (10M -> 500k, 30M -> 2.5M, 60M -> 8.5M, 100M -> 20.5M, 110M -> 24M), `payroll_calculation_balances_zero_sum` (PIT 310k, net 27.590k), NV-003 (gross 45M, BH 30M, 2 NPT -> PIT 895k), kỳ 2025 giữ 7 bậc.
- **Kết quả Mục 1:** `DONE` — `cargo fmt --check`, `cargo test` (75 unit + 1 CLI), `cargo clippy --all-targets -- -D warnings`, `policy_params_integration`, `subsystems_2a_2c_integration`, và `demo_gate` PASS (`snapshot 275|994|7527423999.3681|249|105`, 50 chứng từ). Ghi chú: `contract_alignment` fail trên DB chưa reset (`422` khi đóng kỳ `2026-12` đã tồn tại).

### Mục 2 — Trần BHXH/BHYT theo ngày (chi tiết B)
- **Migration / Test:** `migrations/control/0005_insurance_ref_salary_2026_07.sql`, `tests/policy_params_integration.rs`.
- **Thay đổi dự kiến:** Đóng dòng `INSURANCE_BASE_REF_SALARY` (`2.340.000`, `2024-07-01`) tại `2026-06-30` nếu chưa có dòng `>= 2026-07-01`; thêm dòng `2.530.000` hiệu lực từ `2026-07-01` (`NĐ 161/2026/NĐ-CP`) không đè dòng admin tự thêm.
- **Bất biến kiểm tra:** `2026-06-30` -> `insurance_cap = 46.800.000`; `2026-07-01` & `2026-12-31` -> `insurance_cap = 50.600.000`.
- **Kết quả Mục 2:** `DONE` — `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `policy_params_integration`, và `demo_gate` PASS (`snapshot 275|994|7527423999.3681|249|105`, 50 chứng từ).

### Mục 3 — Trần BHTN theo lương tối thiểu vùng (chi tiết C)
- **Migrations / Modules:** `migrations/control/0006_regional_min_wage_bhtn.sql`, `migrations/client/0020_company_wage_region.sql`, `src/firm/onboarding.rs`, `src/accounting_core/foundation.rs`, `src/payroll/mod.rs`, `docs/api/openapi.yaml`.
- **Đối chiếu văn bản gốc:**
  - NĐ 74/2024/NĐ-CP (01/07/2024–31/12/2025): `4.960.000 / 4.410.000 / 3.860.000 / 3.450.000`.
  - NĐ 293/2025/NĐ-CP (2026): `5.310.000 / 4.730.000 / 4.140.000 / 3.700.000`.
  - NĐ 399/2026/NĐ-CP (từ 01/01/2027): `5.700.000 / 5.080.000 / 4.450.000 / 4.040.000`.
- **Giả định cần chủ dự án xác nhận:** Mặc định `company_profile.wage_region = 1` (Vùng I) khi kích hoạt nếu không truyền `wage_region` và cho các công ty đã có.
- **Bất biến kiểm tra:** Kỳ 2025 Vùng I (`gross = insurance_base = 60M`): BHXH `3.744.000` + BHYT `702.000` + BHTN `600.000` = `5.046.000`.
- **Kết quả Mục 3:** `DONE` — `cargo fmt --check`, `cargo test` (75 unit + 1 CLI), `cargo clippy --all-targets -- -D warnings`, `policy_params_integration` (4.43s), và `demo_gate` PASS (`snapshot 275|994|7527423999.3681|249|105`, 50 chứng từ).

### Mục 4 — An toàn `seed_demo_company` (chi tiết D)
- **Module:** `src/bin/seed_demo_company.rs`.
- **Thay đổi dự kiến:** Kiểm tra host từ `PgConnectOptions::from_str(&cfg.control_database_url)` trước khi kết nối / chạy `DROP DATABASE ... WITH (FORCE)`, chỉ cho phép `127.0.0.1`, `localhost`, `::1`.
- **Bất biến kiểm tra:** Unit test xác nhận host local (`127.0.0.1`, `localhost`, `::1`) pass và host non-local (`db.prod.example.com`) trả lỗi.
- **Kết quả Mục 4:** `DONE` — `cargo fmt --check`, `cargo test` (75 lib + 1 seed_demo_company + 1 user_admin), `cargo clippy --all-targets -- -D warnings`, và `demo_gate` PASS (`snapshot 275|994|7527423999.3681|249|105`, 50 chứng từ).

### Mục 5 — VAT mua/bán trong `seed_demo_company` (chi tiết E)
- **Module:** `src/bin/seed_demo_company.rs` (`demo-pur-20261205`).
- **Thay đổi dự kiến:** Đổi VAT mua 5 Laptop Dell từ 10% sang 8%: `Dr 156 = 100.000.000`, `Dr 1331 = 8.000.000`, `Cr 331 = 108.000.000`, và `ar_ap_ledger` (`SUPPLIER`) = `108.000.000`.
- **Bất biến kiểm tra:** `Dr == Cr == 108.000.000`, TK `331` khớp `ar_ap_ledger` (`108.000.000`).
- **Kết quả Mục 5:** `DONE` — `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `seed_demo_company` (`0109998888`), và `demo_gate` PASS (`snapshot 275|994|7527423999.3681|249|105`, 50 chứng từ).

### Mục 6 — Trả hàng mua (`RETURN_OUT`)
- **Endpoint / Payload:** `POST /api/v1/trading/purchase-returns` (`PurchaseReturnRequest`: `supplier_id`, `warehouse_id`, `item_id`, `posting_date`, `qty`, `original_unit_cost`, `description`, `original_voucher_id`, `original_movement_id`, `idempotency_key: "demo-pret-{month}"`).
- **Bút toán kỳ vọng:** `Dr 331 / Cr 156` theo đơn giá nhập gốc; giảm công nợ NCC trên `ar_ap_ledger` (`DECREASE`) và ghi `inventory_movements` (`RETURN_OUT`).
- **Bất biến kiểm tra:** `có trả hàng mua RETURN_OUT` (> 0 dòng), `công nợ NCC lệch 331 = 0`, `kho lệch 156 = 0`, `tồn kho âm = 0`, `TK 5-9 còn số dư = 0`.
- **Kết quả Mục 6:** `DONE` — `demo_gate` PASS (`snapshot 276|996|7440097242.4075|252|103`, `inventory_movements` tăng từ 249 lên 252 gồm 3 `RETURN_OUT` cho 3 kỳ, `công nợ NCC lệch 331: 0`, `kho lệch 156: 0`).

### Mục 7 — Huỷ và điều chỉnh chứng từ (`void`, `adjust`)
- **Endpoints / Payloads:**
  - `POST /api/v1/accounting/vouchers` (`demo-void-src-{month}`, `Dr 642 / Cr 1111 = 500.000`) -> `POST /api/v1/accounting/vouchers/{id}/void` (`{"reason": "DEMO Huỷ chứng từ hạch toán nhầm"}`).
  - `POST /api/v1/accounting/vouchers` (`demo-adj-src-{month}`, `Dr 642 / Cr 1111 = 1.000.000`) -> `POST /api/v1/accounting/vouchers/{id}/adjust` (`idempotency_key: "demo-adj-{month}"`, `Dr 642 / Cr 1111 = 200.000`).
- **Bút toán kỳ vọng:** Chứng từ gốc bị void chuyển `status = 'REVERSED'`, sinh chứng từ đảo `correction_type = 'FULL_REVERSAL'` (`Dr 1111 / Cr 642 = 500.000`) triệt tiêu về 0; chứng từ điều chỉnh sinh `correction_type = 'ADJUSTMENT'` (`POSTED`).
- **Bất biến kiểm tra:** `có chứng từ đảo FULL_REVERSAL`, `có chứng từ điều chỉnh ADJUSTMENT`, `bút toán lệch = 0`, `quỹ âm theo thời điểm = 0`, `TK 5-9 còn số dư = 0`.
- **Kết quả Mục 7:** `DONE` — `demo_gate` PASS (`snapshot 288|1020|7453897242.4075|252|103`, tăng 12 chứng từ gồm 3 cặp `REVERSED`/`FULL_REVERSAL` và 3 cặp `adj_src`/`ADJUSTMENT`, `bút toán lệch: 0`, `quỹ âm theo thời điểm: 0`).

### Mục 8 — Ngoại tệ: tỷ giá, đánh giá lại cuối kỳ
- **Endpoints / Payloads:**
  - `POST /api/v1/accounting/exchange-rates` (`USD` đầu kỳ & cuối kỳ).
  - `POST /api/v1/accounting/vouchers` (`demo-fx-dep-1` kỳ đầu: `Dr 1122 / Cr 1121 = 25.000.000` = `1.000 USD @ 25.000`).
  - `POST /api/v1/accounting/periods/{period}/fx-revaluation` (`demo-fx-reval-{period}`, `closing_rate` tăng 100 VND/USD mỗi kỳ).
- **Bút toán kỳ vọng:** `Dr 1122 / Cr 413 = 100.000` mỗi kỳ; ghi `fx_revaluation_runs` và `exchange_rates`; kỳ đóng được bình thường.
- **Bất biến kiểm tra:** `có chênh lệch tỷ giá FX` (`exchange_rates` > 0 và `fx_revaluation_runs.voucher_id IS NOT NULL` > 0), `kỳ chưa đóng = 0`, `bút toán lệch = 0`.
- **Kết quả Mục 8:** `DONE` — `demo_gate` PASS (`snapshot 292|1028|7479197242.4075|252|103`, TK `1122` = `25.300.000`, `có chênh lệch tỷ giá FX: 0`, `kỳ chưa đóng: 0`).

### Mục 9 — Thuế TNDN tạm tính (`8211`/`3334`)
- **Endpoint / Payload:** `POST /api/v1/tax/cit-provision` (`{"period_code": period, "non_deductible_expenses": "0", "loss_carryforward": "0", "idempotency_key": "demo-cit-{period}"}`), chạy trước `closing-entries`.
- **Bút toán kỳ vọng:** `Dr 8211 / Cr 3334` theo lợi nhuận kế toán * 20%; sau `closing-entries` TK `8211` kết chuyển hết về `911` (số dư = 0).
- **Bất biến kiểm tra:** `có thuế TNDN 8211/3334` (`cit_provision_runs.voucher_id IS NOT NULL` > 0 và có phát sinh `8211`, `3334`), `TK 5-9 còn số dư = 0`.
- **Kết quả Mục 9:** `DONE` — `demo_gate` PASS (`snapshot 294|1035|8213407207.2657|252|103`, có phát sinh `8211`/`3334` ở kỳ `2026-11`, `TK 5-9 còn số dư: 0`).

### Mục 10 — Xây lắp và dịch vụ
- **Endpoints / Payloads:**
  - `POST /api/v1/construction/projects` (`DA-2026-01`, `contract_value: "500000000"`).
  - `POST /api/v1/construction/projects/{id}/costs` (`MATERIAL` 35M + `LABOR` 15M, `counterpart_account_code: "1121"`, kiểm tra `wip-summary` trước để idempotent).
  - `POST /api/v1/services/contracts` (`HD-DV-2026-01`, `contract_value: "120000000"`).
- **Bút toán kỳ vọng:** `Dr 154 / Cr 1121 = 50.000.000`; `project_costs` khớp hoàn toàn số dư `154`.
- **Bất biến kiểm tra:** `xây lắp & dịch vụ WIP khớp 154` (`construction_projects > 0`, `service_contracts > 0`, `project_costs > 0`, `SUM(project_costs.amount) == GL 154`).
- **Kết quả Mục 10:** `DONE` — `demo_gate` PASS (`snapshot 296|1039|8263407207.2657|252|103`, `DA-2026-01` + `HD-DV-2026-01`, `project_costs` = `50.000.000` khớp `154`).

### Mục 11 — Chứng từ đính kèm, hoá đơn XML giả
- **Endpoints / Payloads:**
  - `POST /api/v1/trading/einvoice/parse` (`mode: "INPUT"`, `<HDon>` XML chỉ chứa dữ liệu `DEMO`).
  - `POST /api/v1/documents/upload` (`doc_type: "INVOICE"`, `file_name: "demo_hdon_0000999.xml"`, `content_type: "application/xml"`, `content_base64`, `linked_voucher_id`, kiểm tra `GET /api/v1/documents` trước để idempotent).
- **Bất biến kiểm tra:** `có chứng từ đính kèm XML DEMO` (`documents` có `demo_hdon_0000999.xml` gắn `linked_voucher_id`), parse XML trả về đúng `invoice_no = 0000999`.
- **Kết quả Mục 11:** `DONE` — `demo_gate` PASS (`snapshot 296|1039|8263407207.2657|252|103`, parse `<HDon>` XML `0000999` và upload `demo_hdon_0000999.xml` gắn `linked_voucher_id`).

### Mục 12 — Công ty demo thứ 2 theo TT133
- **Cấu hình:** `DEMO_MST=0000000133`, `DEMO_REGIME=TT133_2016`, DB `accounting_client_0000000133` (chạy cùng `0000000099` / `TT99_2025`).
- **Bất biến kiểm tra:** Cả `0000000099` (`TT99_2025`) và `0000000133` (`TT133_2016`) đều idempotent (`first == second`) và đạt toàn bộ 17 `CHECKS` trong `demo_gate`.
- **Kết quả Mục 12:** `DONE` — `demo_gate` PASS cho cả 2 công ty:
  - `0000000099` (`TT99_2025`): `296|1039|8263407207.2657|252|103` (17/17 PASS).
  - `0000000133` (`TT133_2016`): `295|1028|8226030046.7692|249|105` (17/17 PASS).
  - Ghi nhận vào `BUGS.md`: `POST /api/v1/trading/sales-returns` hardcode TK `521` nên `TT133_2016` bị `422` (tạm bỏ qua `sales-returns` trên nhánh `TT133_2016` trong `seed_demo.py`).
- **Kết quả Mục 13:** `DONE` — Đã kiểm tra UI trực tiếp tại `http://localhost:5173` với công ty `0000000099`:
  - Đầy đủ dữ liệu thật, 0 lỗi HTTP 4xx/5xx sau đăng nhập, 0 lỗi console runtime trên: Dashboard, Chứng từ, Lập chứng từ, Bảng cân đối TK, Đóng kỳ, Đánh giá lại tỷ giá, BCTC (`B 01-DN`, `B 02-DN`, `B 09-DN`), Thuế GTGT, TSCĐ & CCDC/CPTT, Tiền lương, Thu chi tiền mặt/NH, Bán hàng, Kho & Tính giá, Công nợ 131/331, Chứng từ đính kèm, Danh mục & Thiết lập, Danh sách công ty Firm.
  - Ghi nhận 6 lỗi/thiếu sót UI vào `docs/demo/BUGS.md` (Sổ cái `/general-ledger`, Mua hàng `/purchases`, Nhật ký `/audit`, thiếu menu Xây lắp/Dịch vụ, tràn KPI ở `1280x800`, tab LCTT placeholder).
