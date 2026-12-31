# API Contracts: Backend Root Landing (`036-dev-boot-and-error-boundary`)

## `GET /`
- **Auth**: Public (same as `GET /health`; no business or tenant data exposed).
- **Response `200 OK` (`text/html; charset=utf-8`)**:
  - Lightweight HTML page confirming `MoneyFlow API (accounting)` is running and providing a clickable link to `http://localhost:5173` / `http://127.0.0.1:5173`.
