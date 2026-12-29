# AS-IS cho demo data (commit 015fc63, khảo sát 2026-12-29)

## Stack
- Rust 2024, Actix Web 4, SQLx 0.8, PostgreSQL (src/lib.rs, src/firm/db.rs).
- 1 DB control + 1 DB cho mỗi công ty (accounting_client_<mst>).
- Env thật: BIND_ADDR, CONTROL_DATABASE_URL, COOKIE_SECURE, DOCUMENT_STORAGE_DIR (src/config.rs).
- Seeder có sẵn: chỉ user dev (src/bin/seed_dev_users.rs) và COA (POST /api/v1/accounting/accounts/seed).

## Coverage của scripts/seed_demo.py (TT99_2025)
| Phần | Seed |
|---|---|
| Công ty, COA, kỳ, số dư đầu kỳ | Có |
| Khách, NCC, kho, hàng, ngân hàng, phòng ban, nhân viên | Có |
| Mua nhiều dòng, bán, hàng bán trả lại, chuyển kho | Có |
| Thu/trả công nợ (đủ, một phần, còn nợ) có phân bổ | Có |
| Thu chi trực tiếp, lương, TSCĐ, chi phí trả trước | Có |
| Tính giá BQ cuối kỳ, khấu trừ GTGT, kết chuyển, đóng kỳ | Có |
| Trả hàng mua | Có (`demo-pret-{month}`, `RETURN_OUT`) |
| Huỷ & điều chỉnh chứng từ (`void`, `adjust`) | Có (`FULL_REVERSAL`, `ADJUSTMENT`) |
| Ngoại tệ (tỷ giá, đánh giá lại 413) | Có (`USD`, `demo-fx-reval-{period}`) |
| Thuế TNDN tạm tính (`8211`/`3334`) | Có (`demo-cit-{period}`) |
| Khoá năm | Chưa |
| Xây lắp, dịch vụ | Có (`DA-2026-01`, `HD-DV-2026-01`, WIP khớp `154`) |
| Chứng từ đính kèm, nhập XML hoá đơn | Có (`demo_hdon_0000999.xml`, parse `<HDon>`) |
| TT133 (DEMO_REGIME=TT133_2016) | Có (`0000000133`, `demo_gate` PASS; trừ `sales-returns` ghi `BUGS.md`) |

## Mới từ 4b69731
- Đã sửa: idempotency của /trading/receipts (migration client 0019), phân trang /accounting/vouchers (limit 1..500, X-Total-Count), .env.example.
- Thêm statutory_policy_params (migration control 0004, src/firm/policy_params.rs); lương và thuế TNDN đọc tham số theo ngày.
- Thêm seeder src/bin/seed_demo_company.rs (MST 0109998888, kỳ 2026-12 mở).

## Đã kiểm tra trên 015fc63
- cargo test, fmt, clippy: đạt (một số integration test đang #[ignore], chưa chạy).
- Frontend: vitest 82/82, build đạt.
- src/bin/demo_gate.rs: PASS. seed_demo_company chạy 2 lần: đạt.

## Phát hiện (chưa sửa)
1. ~~Biểu thuế TNCN 7 bậc~~ -> **Đã sửa (Mục 1):** Biểu 5 bậc (Luật 109/2025/QH15 Điều 9) áp dụng từ 2026-01-01, giữ 7 bậc <= 2025.
2. ~~Trần BHXH: tham số 2.340.000 để ngỏ~~ -> **Đã sửa (Mục 2):** `migrations/control/0005_insurance_ref_salary_2026_07.sql` đóng `2.340.000` tại `2026-06-30` và thêm `2.530.000` từ `2026-07-01` (NĐ 161/2026/NĐ-CP, trần 50,6 triệu).
3. ~~Trần BHTN dùng chung trần BHXH~~ -> **Đã sửa (Mục 3):** Tách `unemployment_cap` = 20 x lương tối thiểu vùng (`migrations/control/0006_regional_min_wage_bhtn.sql`, `migrations/client/0020_company_wage_region.sql`, `openapi.yaml`). Giả định mặc định `wage_region = 1`.
4. ~~seed_demo_company: DROP DATABASE ... WITH (FORCE) không kiểm tra host~~ -> **Đã sửa (Mục 4):** Kiểm tra host qua `PgConnectOptions` (`127.0.0.1`, `localhost`, `::1`); `INSERT` thẳng vẫn ghi nhận trong `BUGS.md`.
5. ~~seed_demo_company: mua laptop VAT 10% nhưng bán 8%~~ -> **Đã sửa (Mục 5):** `demo-pur-20261205` đổi sang VAT 8% (`1331 = 8.000.000`, `331` & `ar_ap_ledger = 108.000.000`).
6. VAT_REDUCED_RATE (hết hạn 31/12/2026) được lưu nhưng code không dùng.

## Đã kiểm tra giao diện (Mục 13)
Đã kiểm tra trực tiếp trên `http://localhost:5173` (`0000000099`): Dashboard, Chứng từ, Bảng cân đối TK, Đóng kỳ, FX, BCTC (`B 01/02/09-DN`), GTGT, TSCĐ/CPTT, Tiền lương, Tiền mặt/NH, Bán hàng, Kho, Công nợ, Tài liệu đính kèm, Danh mục/Thiết lập đều có dữ liệu thật (0 lỗi HTTP sau đăng nhập). Các lỗi phát hiện (`/general-ledger`, `/purchases`, `/audit`, thiếu menu Xây lắp/Dịch vụ, tràn KPI `1280x800`, LCTT placeholder) đã ghi vào `docs/demo/BUGS.md`.
