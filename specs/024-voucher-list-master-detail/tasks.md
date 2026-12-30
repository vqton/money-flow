---
description: "Task list for feature 024-voucher-list-master-detail"
---

# Tasks: Danh sách chứng từ Master-Detail

- [x] T001 Create `src/accounting_core/voucher_detail.rs` (`GET /api/v1/accounting/vouchers/{id}`), export in `mod.rs`, register in `lib.rs`, and update `docs/api/openapi.yaml`
- [x] T002 Add `tests/voucher_detail_integration.rs` (`401`, `200` lines + VAT metadata, `404`) and run `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and live PG test
- [x] T003 Add `VoucherDetailDto` & `glApi.getVoucher(id)` in `frontend/src/api/client.ts`
- [x] T004 Upgrade `frontend/src/pages/gl/VoucherListPage.tsx` (KPI Strip + Filter Strip + Master Grid + 3-tab Bottom Detail Panel) and expand `VoucherListPage.test.tsx`
- [x] T005 Run `npm test && npm run build`, `/requesting-code-review`, live browser verification (`browser` subagent + screenshot), `codegraph sync`, commit (`caveman-commit`), and `git push`
