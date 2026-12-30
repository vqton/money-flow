---
description: "Task list for feature 026-purchase-form-misa-fast-ux"
---

# Tasks: Mua hàng Hybrid MISA AMIS + FAST Business UX

- [x] T001 Upgrade `frontend/src/pages/trading/PurchaseFormPage.tsx` (70/30 header + KPI, XML HĐĐT bar, 3 tabs, dense `<Table rowKey="_rowKey">` with `BigInt` `Thành tiền`, `retry: false`, `optionFilterProp="label"`)
- [x] T002 Add `key={activeClient?.company_id ?? 'none'}` on `<PurchaseFormPage />` in `frontend/src/pages/WorkspacePage.tsx`
- [x] T003 Expand `frontend/src/pages/trading/TradingForms.test.tsx` with 3-tab & `masterDataError` DOM tests for `PurchaseFormPage`
- [x] T004 Run `npm test && npm run build`, `/requesting-code-review`, live browser verification (`browser` subagent + screenshot), `codegraph sync`, commit (`caveman-commit`), and `git push`
