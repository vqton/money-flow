# Implementation Plan: Reliable Local Boot, Root Redirect & Frontend Error Boundary (`036-dev-boot-and-error-boundary`)

**Branch**: `036-dev-boot-and-error-boundary` | **Date**: 2026-12-31 | **Spec**: [spec.md](file:///d:/money-flow/specs/036-dev-boot-and-error-boundary/spec.md)

## Summary
1. **Frontend `ErrorBoundary`**: Add `frontend/src/components/ErrorBoundary.tsx` + Vitest test `ErrorBoundary.test.tsx`, and wrap `<App />` in `frontend/src/main.tsx`.
2. **Vite IPv4 Host Pinning**: Set `server.host: '127.0.0.1'` in `frontend/vite.config.ts`.
3. **Launcher Readiness Gate**: Update `start.ps1` `-Open` job to wait for both `http://127.0.0.1:8080/health` and `http://127.0.0.1:5173/` (`200 OK`) before opening `http://127.0.0.1:5173`.
4. **Backend Root Landing (`GET /`)**: Add `root_landing` (`#[get("/")]`) in `src/lib.rs` (plus unit/integration check in `tests/http_smoke.rs` or `src/lib.rs` tests).

## Technical Context
- **Language/Version**: Rust 2024 (`actix-web 4`), TypeScript / React 19 / Ant Design 5 / Vite 6, PowerShell 5.1.
- **Database Changes**: None (`0` migrations).
- **Constitution Check**: All 5 principles pass cleanly; zero financial/auth surface changes.

## Project Structure
```text
src/lib.rs                                        # GET / landing handler + unit test
start.ps1                                         # Wait for :8080/health + :5173 before -Open
frontend/vite.config.ts                           # server.host = '127.0.0.1'
frontend/src/main.tsx                             # Wrap <App /> in <ErrorBoundary>
frontend/src/components/ErrorBoundary.tsx         # React ErrorBoundary with recovery button
frontend/src/components/ErrorBoundary.test.tsx    # Vitest behavioral test
```
