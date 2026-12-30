---
description: "Task list for feature 022-login-page-misa-amis-ux"
---

# Tasks: Login Page MISA AMIS UX

## Phase 1: TDD Tests (Red)

- [x] T001 Create `frontend/src/pages/LoginPage.test.tsx` testing DOM rendering (`MoneyFlow`, `TT99/2025 · TT133/2016 · Luật 88/2015`, `Tên đăng nhập`, `Mật khẩu`, `Đăng nhập`) and `mapLoginError` (`401`, `429`, generic `Error`)

## Phase 2: Implementation (Green)

- [x] T002 Upgrade `frontend/src/pages/LoginPage.tsx` with `mapLoginError`, inline Zod `Form.Item` validation (`validateStatus`/`help`), and MISA AMIS-inspired `#f8fafc` + `#4f46e5` responsive card layout (honest UI, no unbacked buttons)

## Phase 3: Verification, Review & Sync

- [x] T003 Run `npm test && npm run build` in `frontend/`
- [x] T004 Run `/requesting-code-review`, live browser verification (`browser` subagent + screenshot), `codegraph sync`, commit (`caveman-commit`), and `git push`
