# Research: Reliable Local Boot, Root Redirect & Frontend Error Boundary (`036-dev-boot-and-error-boundary`)

## 1. Root Cause of `127.0.0.1:8080/` 404
- **Decision**: Add `#[get("/")]` in `src/lib.rs` returning `200 OK` (`text/html; charset=utf-8`) with service status (`accounting` API) and a direct link to `http://localhost:5173`.
- **Rationale**: `src/lib.rs` only registered `health` (`/health`) and `/api/v1/*`. Users clicking `127.0.0.1:8080` in terminal output saw a browser 404.
- **Alternatives considered**: Serving `frontend/dist` directly from Actix in dev (rejected: in dev mode Vite HMR on `:5173` is the active UI, and serving stale `dist/` would confuse developers).

## 2. Root Cause of `localhost:5173` Blank Page & Startup Race
- **Decision**:
  1. Bind `server.host: '127.0.0.1'` in `frontend/vite.config.ts` while keeping `port: 5173`.
  2. Update `start.ps1` `-Open` readiness loop to poll **both** `http://127.0.0.1:8080/health` and `http://127.0.0.1:5173/` before launching the browser.
  3. Wrap `<App />` in `frontend/src/components/ErrorBoundary.tsx` inside `frontend/src/main.tsx`.
- **Rationale**: Prevents IPv4/IPv6 `localhost` mismatch on Windows, prevents opening Vite before `cargo run` finishes compiling, and replaces silent React white screens with a Vietnamese recovery card (`Tải lại trang`).
