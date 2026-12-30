---
description: "Task list for feature 025-partners-kpi-and-balance-ui"
---

# Tasks: Partners KPI & Live AR/AP Balance Grid

- [x] T001 Upgrade `frontend/src/pages/mdm/PartnersPage.tsx` with `treasuryApi.arApSummary()`, 4-card KPI Strip, filter pills, `Dư nợ hiện tại` (`BigInt`), precomputed `_rowKey`, and error `Alert`s
- [x] T002 Add `key={activeClient?.company_id ?? 'none'}` on `<PartnersPage />` in `frontend/src/pages/WorkspacePage.tsx`
- [x] T003 Expand `frontend/src/pages/mdm/PartnersPage.test.tsx` (loading, empty, error, populated KPI + `131`/`331` balance)
- [x] T004 Run `npm test && npm run build`, `/requesting-code-review`, live browser verification (`browser` subagent + screenshot), `codegraph sync`, commit (`caveman-commit`), and `git push`
