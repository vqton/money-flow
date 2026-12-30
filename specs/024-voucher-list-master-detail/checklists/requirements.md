# Specification Quality Checklist: Danh sách chứng từ Master-Detail

- [x] Backend-first: `GET /api/v1/accounting/vouchers/{id}` implemented in dedicated `voucher_detail.rs` (< 500 prod lines)
- [x] No silent sample fallback; precomputed `_rowKey`; `useQuery` error `Alert`
- [x] Vitest DOM tests + live PG integration test + live browser verification planned
