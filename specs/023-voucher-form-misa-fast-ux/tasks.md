---
description: "Task list for feature 023-voucher-form-misa-fast-ux"
---

# Tasks: Lập chứng từ Hybrid MISA AMIS + FAST Business + XML HĐĐT

## Phase 1: TDD Tests (Red)

- [x] T001 Add `buildLinesFromParsedEInvoice` tests (`INPUT` and `OUTPUT` balanced `BigInt` equilibrium) and DOM assertions (XML HĐĐT bar, `Tổng tiền` KPI, 2 tabs, `is_detail` filtering) in `frontend/src/pages/gl/VoucherFormPage.test.tsx`

## Phase 2: Implementation (Green)

- [x] T002 Upgrade `frontend/src/pages/gl/VoucherFormPage.tsx` with XML HĐĐT import (`tradingApi.parseEInvoiceXml`), leaf-only COA `<Select>`, 70/30 header + KPI strip, 2 tabs (`Hạch toán` & `Hóa đơn GTGT`), and `Ghi sổ & Thêm mới` / `Ghi sổ chứng từ` actions

## Phase 3: Verification, Review & Sync

- [x] T003 Run `npm test && npm run build` in `frontend/`
- [x] T004 Run `/requesting-code-review`, live browser verification (`browser` subagent + screenshot), `codegraph sync`, commit (`caveman-commit`), and `git push`
