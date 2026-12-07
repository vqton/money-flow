# Conflict Resolution Log (`chore/resolve-conflicts`)

**Date:** `2026-12-07`  
**Branch:** `chore/resolve-conflicts` (from `HEAD` `bd7c642`; safety backup branch `backup/pre-resolve-2026-12-07`)  
**External Backups Created:** `..\money-flow-status-before.txt`, `..\money-flow-backup-1-plan\`, git stash `pre-resolve snapshot`

---

## 1. Resolution Matrix

| # | Xung đột | Quyết định | Commit | Trạng thái |
|---|---|---|---|---|
| **A1** | `backend/` (56 files), `docs/plan/` (7 files), và 5 root docs (`APP_CONTEXT.md`, `DEV_STATUS.md`, `DEV_STATUS.new.md`, `PREREQUISITES.md`, `PROJECT.md`) bị xóa chưa commit (`D`) | Đã tag `legacy/backend-bd7c642`, sau đó xóa cố ý toàn bộ code/tài liệu cũ theo quyết định clean restart của Vincent (`ff400ac`, D11 / [ADR-0004](adr/0004-clean-restart.md)) | `ff400ac` | **Superseded: cố ý xóa (D11)** |
| **A2** | `backend/` cũ ở `HEAD` không biên dịch được (`12` lỗi `lib`, `50` lỗi `lib test`) | Không sửa; code `backend/` cũ đã bị loại bỏ hoàn toàn trong clean restart (`ff400ac`, D11) | `ff400ac` | **Won't Fix** |
| **B1** | `AGENTS.md:6-24` tham chiếu `backend/` cũ và `42` test | Dọn sạch tham chiếu `backend/` cũ, khôi phục lệnh chuẩn `cargo test` tại root và mô tả kiến trúc mục tiêu `src/` (`c459473`, D11) | `c459473` | **Resolved** |
| **B2** | `docs/brd/STATUS.md:21` ghi `none attached -> not found` mâu thuẫn với `16-audit-report.md` (đã đối chiếu **42 văn bản chính thức**) | Cập nhật `STATUS.md:21` thành **42 verified** (35 PDF có text layer + 7 HTML `phapluat.gov.vn`) trên tổng 53 file trong `Official_text/` và liệt kê các văn bản còn thiếu (D6) | `a3c6743` | **Resolved** |
| **B3** | Thư mục untracked `1/plan/` trùng 7 file với `docs/plan/` | Kiểm tra SHA-256 (7/7 giống nhau 100%), giữ bản `docs/plan/` và xóa `1/` sau khi đã backup ra `..\money-flow-backup-1-plan\` (D6) | `a3c6743` | **Resolved** |
| **B4** | Tên `docs/discovery/DEVELOPMENT_GUIDELINES.md` lệch với `DEVELOPER_GUIDELINES.md` ở root | Giữ `DEVELOPER_GUIDELINES.md`, đổi tên file discovery thành `docs/discovery/DEVELOPER_GUIDELINES.md` và cập nhật tham chiếu (D6) | `a3c6743` | **Resolved** |
| **B5** | `README.md` chỉ có `# money-flow` | Viết `README.md` đầy đủ (mục đích, kiến trúc 5 lớp, cấu trúc thư mục, lệnh build/test, liên kết BRD & `AGENTS.md`) (D6) | `a3c6743` | **Resolved** |
| **C1** | `CODE_QUALITY_STANDARD.md:25` yêu cầu `docs/adr/` nhưng thư mục không tồn tại | Tạo `docs/adr/` (`0001-record-architecture-decisions.md`, `0002-brd-id-scheme-and-audit-handling.md` cho D0–D4) và biến `docs/decisions.md` thành chỉ mục (D7) | `e122646` | **Resolved** |
| **C2** | `DEVELOPER_GUIDELINES.md:41,44-53` yêu cầu `#[audit_trail]` và README cho từng migration/module | Bỏ `#[audit_trail]`, chuẩn hóa thành `audit_logs` trong cùng transaction `BEGIN..COMMIT`; hạ README per-migration/module xuống khuyến nghị cho module mới (D7) | `e122646` | **Resolved** |
| **C3** | `AGENTS.md:107` tham chiếu `backend/migrations/20261119000000_init.sql` (không tồn tại) vs. `backend/src/db/migrations/` | Cập nhật `AGENTS.md` §9 trỏ về kiến trúc mục tiêu `src/db/` sau clean restart (`c459473`, D11) | `c459473` | **Resolved** |
| **C4** | Trùng lặp chuẩn governance giữa `AGENTS.md`, `GEMINI.md`, `CODE_QUALITY_STANDARD.md`, `DEVELOPER_GUIDELINES.md`, `TESTING_STRATEGY.md` | Đặt `AGENTS.md` làm nguồn sự thật duy nhất; rút gọn `GEMINI.md` chỉ giữ tham chiếu tới `AGENTS.md` (D7) | `e122646` | **Resolved** |
| **D1** | `.env.example:5` có `JWT_SECRET` nhưng `AGENTS.md` ghi API lịch sử tin `created_by`/`actor` từ client | Cập nhật [ADR-0003](adr/0003-server-derived-identity.md); **được thay thế bởi [ADR-0009](adr/0009-hybrid-architecture.md)** (chuyển từ JWT sang session server-side trong `registry.db`, vẫn giữ nguyên nguyên tắc định danh lấy từ server) (D14) | `c459473` | **Superseded by ADR-0009** |
| **E1** | Root `Cargo.toml` và `src/main.rs` placeholder cần chuyển thành nền sạch cho clean restart | Cấu hình root `Cargo.toml` (`rust_decimal`, `serde`, `uuid`, `thiserror`, `tracing`) và skeleton 5 lớp (`src/lib.rs`, `src/models.rs`, `src/error.rs`, ...); `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` đều pass với 0 cảnh báo (`658bf36`) | `658bf36` | **Resolved** |
| **E2** | Kiểm tra `backend/Cargo.toml` so với `AGENTS.md` | Xác nhận `backend/Cargo.toml` có đủ `axum 0.8`, `rusqlite 0.43`, `thiserror 2.0.21`, `tracing 0.1`, `proptest 1.6`, `rust_decimal 1.43` (D9) | `584b3a2` | **Resolved** |
| **F1** | Thiếu bản gốc `TT 48/2019/TT-BTC`, `Luật BHYT`, NĐ hướng dẫn `Luật TNCN 109/2025`, các NĐ xử phạt `VPHC`, bản text-layer `NQ 353/NQ-CP` (`06/11/2026`) | Tải 14 văn bản chính thức (`QĐ 1760/QĐ-BTC`, `46/2014`, `51/2024`, `253/2026`, `87/2026`, các NĐ `VPHC` `41/2018`..`330/2026`) + tạo `NQ-353_OCR.txt` tham chiếu; lập `legal-impact-F1.md` và ghi `NOT FOUND` cho bản text tải trực tiếp của `TT 48/2019` & `Luật 25/2008` (D12) | `5b8a676` | **Resolved** |
| **F2** | 4 quyết định kinh doanh mở (đại lý thuế, ngưỡng SoD, ngoại tệ Phase 1/2, danh sách pilot cutover `01/07/2027`) | Chuyển thành 4 ADR mặc định tạm thời có thể đảo ngược ([ADR-0005](adr/0005-tax-agent-filing-signature.md)..[0008](adr/0008-pilot-client-selection.md)), khung chọn pilot ([PILOT_SELECTION.md](pilot/PILOT_SELECTION.md)) và checklist 1 trang ([OWNER_DECISIONS.md](OWNER_DECISIONS.md)) (D13) | *(F2 commit)* | **Resolved** |
| **G1** | Kiến trúc Hybrid (`Rust + SQLite DB-per-client + Command Sync`) | Chuẩn hóa vào [ADR-0009](adr/0009-hybrid-architecture.md) (`Proposed`), [STRUCTURE.md](architecture/STRUCTURE.md), [POC-PLAN.md](architecture/POC-PLAN.md); chờ POC (`POC-00..19`) và Owner Decisions `#5–#8` (D14) | `b87af41`.. | **Proposed (Pending POC & #5–#8)** |
| **H1** | Trùng số `ADR-0005` (`0005-tax-agent` vs `0005-hybrid-architecture`) | Đổi tên Hybrid ADR thành [0009-hybrid-architecture.md](adr/0009-hybrid-architecture.md), cập nhật toàn bộ tham chiếu và lập [docs/adr/INDEX.md](adr/INDEX.md) | `d332ec0` | **Resolved** |
| **H2** | Kiểm tra tick `[x]` trong `docs/OWNER_DECISIONS.md` | Mục `#1–#4` được tick bởi commit tự động (`0825212`), không phải commit riêng của Vincent → hoàn tác về `[ ]` kèm ghi chú chờ chủ sở hữu xác nhận | `d332ec0` | **Pending Owner Confirmation** |
| **H3** | Tài liệu `docs/discovery/*` (`2026-12-07`) lệch với trạng thái hiện tại | Gắn nhãn `Superseded by docs/BASELINE.md` ở cả 6 file và hợp nhất sự thật hiện hành vào [docs/BASELINE.md](BASELINE.md) | `d332ec0` | **Resolved** |

---

## 2. Cần chủ sở hữu quyết định (Vincent)

| # | Quyết định cần chốt | Các phương án | Hệ quả | Hạn chót đề xuất |
|---|---|---|---|---|
| **1** | **Chức năng Đại lý thuế** (`docs/brd/open-items.md` §2.2) | **A:** Công ty dịch vụ kế toán ký trực tiếp tờ khai thay khách hàng.<br>**B:** Chỉ lập dự thảo/XML để *Client Director* tự ký nộp. | Quyết định luồng chữ ký số (`USB Token/HSM`), chứng chỉ đại lý thuế trên `PRACTICE` và trách nhiệm pháp lý. | Trước Phase 2 (`01/03/2027`) |
| **2** | **Ngưỡng phê duyệt trọng yếu (SoD)** (`docs/brd/open-items.md` §2.3) | **A:** Mọi chứng từ *Post* hoặc *Void* đều qua *Chief Accountant*.<br>**B:** *Client-facing Accountant* tự *Post* dưới ngưỡng (ví dụ `50M VND`), trên ngưỡng bắt buộc *Chief Accountant*. | Ảnh hưởng trực tiếp đến rule `Maker != Checker` trong `auth.rs` / `handlers/voucher.rs` và tốc độ nhập liệu (~10 clients/nhân viên). | Trước Phase 1 fix (`15/01/2027`) |
| **3** | **Đồng tiền hạch toán ngoại tệ ở Phase 1** (`docs/brd/03-module-gl.md` §12) | **A:** Phase 1 chỉ hỗ trợ đồng tiền hạch toán `VND` (giao dịch ngoại tệ quy đổi VND).<br>**B:** Hỗ trợ ngay đồng tiền hạch toán là ngoại tệ (`TT 99/2025 Đ4–5`). | Giảm phức tạp quy đổi BCTC (`B 01-DN`) ở Phase 1 hoặc phải thiết kế *functional currency* ngay từ đầu. | Trước Phase 1 fix (`15/01/2027`) |
| **4** | **Danh sách 3–5 khách hàng Pilot cho Cutover `01/07/2027`** (`docs/brd/15-module-mig.md` §8) | Chọn 3–5 *client companies* đại diện cả **TT 99/2025** & **TT 133/2016**, cả *Trading* & *Services*. | Cần thiết để chạy *Parallel Run* 1–2 tháng trước ngày `01/07/2027`. | Trước `01/05/2027` |
