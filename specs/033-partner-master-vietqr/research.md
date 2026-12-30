# Research: Customer & Supplier Master Details + VietQR Lookup

**Feature**: `033-partner-master-vietqr` | **Date**: 2026-12-30

## 1. VietQR Business Lookup Transport

- **Decision**: Call `https://api.vietqr.io/v2/business/{taxCode}` directly from the frontend (`frontend/src/api/vietqr.ts`) using native `fetch` with a 5-second `AbortController` timeout.
- **Rationale**:
  - `Cargo.toml` does not include `reqwest`; adding `reqwest` + TLS crates increases Rust compile time and binary size unnecessarily on 8 GB RAM Windows.
  - VietQR's public v2 business endpoint returns CORS headers for browser `fetch`, and offline/air-gapped deployments simply catch network errors and display a non-blocking warning while preserving manual entry.
- **Alternatives considered**: Backend proxy endpoint using `reqwest`. Rejected to avoid extra Cargo dependencies and compile overhead.

## 2. Two-Level Vietnamese Address Parsing

- **Decision**: `splitVietnameseAddress(rawAddress: string)` splits on `,`, trims `, Việt Nam` / `Vietnam` suffix if present, assigns the final segment to `province` (`Tỉnh / Thành phố`), and joins preceding segments into `wardStreet` (`Phường/Xã, Đường, Số nhà`). If fewer than 2 segments exist, the entire string goes into `wardStreet`.
- **Rationale**: Complies with `GEMINI.md` 2-level Vietnamese address rule (`Province/City` + `Ward/Commune, Street, House No.`) while remaining 100% editable by the accountant.

## 3. Backwards-Compatible Partner Schema & DTOs

- **Decision**: Add nullable/defaulted columns to `customers` and `suppliers` in `0026_partner_details.sql` and mark all new fields `#[serde(default)]` on `CreatePartnerRequest` and `UpdatePartnerRequest`.
- **Rationale**: Existing integration tests (`trading_gl_integration.rs`, `treasury_clearing_integration.rs`) and `ServicePurchaseFormPage` / `PurchaseFormPage` continue working without modification.
