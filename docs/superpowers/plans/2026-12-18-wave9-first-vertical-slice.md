# Wave 9 Plan: First End-to-End Vertical Slice

**Goal:** Deliver the first fully integrated frontend/backend workflow on real PostgreSQL data:
`Login → Firm Dashboard → Select Client → Client Workspace → Load Company Information`.

## Tasks

1. **Backend (`src/accounting_core/foundation.rs` & `frontend/src/api/client.ts`)**
   - Verify `GET /api/v1/accounting/config` returns the active client's company information (`mst`, `legal_name`, `regime`, `costing_method`, `block_negative_stock`, `enable_construction`, `enable_services`) using `ActiveClient::resolve`.
   - Add `setupApi.getConfig()` and `setupApi.updateConfig()` in `frontend/src/api/client.ts`.

2. **Frontend (`frontend/src/pages/setup/CompanySetupPage.tsx`)**
   - Replace local `useState` stub with `useQuery(['accounting', 'config'], setupApi.getConfig)` and `useMutation(setupApi.updateConfig)`.
   - Show loading spinner, error alert, and real server data.

3. **Verification**
   - `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
   - `npm test` + `npm run build` in `frontend/`.
   - Live browser E2E: `Login → Firm Dashboard → Select Client → Client Workspace → Load Company Information`.
