# Live End-to-End Smoke Test Plan

**Goal:** Verify `accounting` backend (`cargo run`) + `frontend/` (`npm run dev`) work end-to-end against live PostgreSQL 16.14 (`127.0.0.1:5432`).

## Tasks

1. **Start Backend & Frontend**
   - Start Rust Actix Web server (`cargo run`) on `127.0.0.1:8080` (with `DATABASE_URL` pointing to `accounting_control`).
   - Start Vite dev server (`npm run dev`) in `frontend/` on `127.0.0.1:5173` (proxying `/api` to `127.0.0.1:8080`).

2. **Browser E2E Verification (`browser` subagent)**
   - Open `http://127.0.0.1:5173`.
   - Log in as `owner` / `admin123` (`AUTH-001`).
   - Verify Firm Dashboard (`FIRM-DASH-001`) loads without console/network errors.
   - Navigate to `Danh sách Khách hàng` (`FIRM-CLI-001`) and `Tiếp nhận Khách hàng` (`FIRM-ONB-001`).
   - Verify logout clears session and returns to `AUTH-001`.

3. **Cleanup & Report**
   - Stop daemon servers and report observed results.
