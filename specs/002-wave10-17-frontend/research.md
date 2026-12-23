# Research: Wave 10.17 Frontend Decisions

## 1. URL Routing (`react-router-dom` v7)
- `react-router-dom` (`^7.2.0`) is already in `frontend/package.json` but unused (`WorkspacePage` holds `route` only in `useState`).
- **Decision:** Keep `RouteKey` (`FIRM-DASH-001`, `ACC-GL-001`, etc.) as the internal permission/menu key and add a bi-directional `ROUTE_PATHS: Record<RouteKey, string>` map (`/`, `/vouchers`, `/purchases`, `/sales`, `/sales-returns`, `/inventory`, `/ar-ap`, `/period-close`, etc.) synced with `useLocation` / `useNavigate` inside `BrowserRouter`.
- **Rationale:** Zero breakage to existing `AppShell` props or existing tests while enabling `F5` reload, browser Back/Forward, and bookmarkable URLs.

## 2. Eliminating Client-Switch `409` Race
- **Finding:** During `/browser test happy paths`, clicking the header `ClientSelector` triggered `POST /api/v1/firm/clients/{id}/switch` while an in-flight `GET /api/v1/accounting/periods` (with old `X-Client-Context`) returned `409 Conflict`.
- **Decision:** Add `onMutate: async () => { await queryClient.cancelQueries(); }` in `switchMutation` so all active client-scoped queries are aborted *before* the server session switches `active_company_id`, then `queryClient.clear()` + `setExpectedClientContext(res.active_company_id)` in `onSuccess`.

## 3. Zero-Float Monetary Preview in Multi-Line Purchase Form
- **Decision:** Use `parseDecimalScaled` (`BigInt` 4-decimal scaled integer) for line totals, proportional freight preview, and invoice allocation totals; pass raw decimal strings to backend APIs and `<Statistic formatter={(v) => String(v)} />`.
