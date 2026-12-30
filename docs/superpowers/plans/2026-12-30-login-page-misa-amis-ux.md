# Login Page MISA AMIS UX Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Upgrade `frontend/src/pages/LoginPage.tsx` to a clean, responsive MISA AMIS-inspired login screen (Slate `#f8fafc` + Indigo `#4f46e5`, brand header, statutory compliance pill, inline Zod field validation, and `401`/`429` error `Alert` mapping) with Vitest DOM behavioral tests and live browser verification.

**Architecture:** Pure frontend enhancement in `LoginPage.tsx` backed by existing `authApi.login` (`POST /api/v1/auth/login` HttpOnly session cookie + 5-failure rate limit). No backend changes, no dead/unbacked OAuth/QR/self-signup buttons.

**Tech Stack:** React 19, TypeScript, Ant Design 5, `react-hook-form`, `zod`, Vitest (`renderToStaticMarkup`).

## Global Constraints

- Follow `.agents/rules/accounting-ui-standard.md` and `GEMINI.md §4`: Tailwind Slate/Indigo (`#f8fafc`, `#4f46e5`), `Be Vietnam Pro`, honest UI (no unbacked buttons), Vitest DOM behavioral tests (`renderToStaticMarkup`).
- Verify with `npm test && npm run build` in `frontend/` and live browser verification (`browser` subagent + screenshot evidence).

## Review Focus

- Empty username/password submit must show inline Zod validation errors without calling `authApi.login`.
- HTTP `401` (`ApiClientError`) must display `Sai tên đăng nhập hoặc mật khẩu`.
- HTTP `429` (`ApiClientError`) must display rate-limit lock guidance (`Tài khoản hoặc IP tạm khóa do đăng nhập sai quá nhiều lần. Vui lòng thử lại sau.`).
- Card must remain responsive on narrow mobile viewports (`maxWidth: 420`, `width: '100%'`, `margin: 16`).
- Zero fake/dead links (`QR`, `Google`, `Quên mật khẩu`, `Đăng ký`).

---

### Task 1: Vitest DOM & Validation Tests (`LoginPage.test.tsx`)

**Files:**
- Create: `frontend/src/pages/LoginPage.test.tsx`

- [ ] **Step 1: Write failing behavioral DOM + error-mapping tests**
  - Test `renderToStaticMarkup(<LoginPage onSuccess={() => {}} />)` renders brand header (`MoneyFlow`), statutory pill (`TT99/2025 · TT133/2016 · Luật 88/2015`), `Tên đăng nhập`, `Mật khẩu`, `Đăng nhập` button, and admin-provisioned notice.
  - Test `mapLoginError(err)` maps `ApiClientError(401, ...)` -> `'Sai tên đăng nhập hoặc mật khẩu'`, `ApiClientError(429, ...)` -> rate-limit message, and generic `Error` -> `err.message`.
- [ ] **Step 2: Run `Push-Location frontend; npx vitest run src/pages/LoginPage.test.tsx; Pop-Location`** -> expect FAIL (`mapLoginError` not exported yet).

### Task 2: Upgrade `LoginPage.tsx`

**Files:**
- Modify: `frontend/src/pages/LoginPage.tsx`

- [ ] **Step 1: Export `mapLoginError(err: unknown): string` and add `zodResolver`/field validation**
  - Wire `Form.Item` `validateStatus={errors.username ? 'error' : undefined}` and `help={errors.username?.message}` for both `username` and `password`.
- [ ] **Step 2: Implement MISA AMIS-inspired layout**
  - Top bar with `MoneyFlow Kế toán` + `TT99/2025 · TT133/2016 · Luật 88/2015` tag.
  - Centered `420px` elevated `Card` (`borderRadius: 12`, `#e2e8f0` border, soft shadow) with `Đăng nhập hệ thống`, `Nền tảng kế toán dịch vụ đa doanh nghiệp`, error `Alert`, `Input` + `Input.Password` (eye toggle), Indigo `#4f46e5` submit button, and `Tài khoản do Quản trị viên nội bộ cấp.` footer.
- [ ] **Step 3: Run `Push-Location frontend; npm test; npm run build; Pop-Location`** -> expect 100% PASS.

### Task 3: Code Review, Live Browser Verification & Sync

- [ ] **Step 1: Run `/requesting-code-review` on `LoginPage.tsx` + `LoginPage.test.tsx`.**
- [ ] **Step 2: Start `npm run dev:all` and delegate to `browser` subagent to verify `/login` UI, invalid login error `Alert`, and successful login (`chief_dev` / `DevPass@2026`) with screenshot evidence.**
- [ ] **Step 3: Stop dev server, run `codegraph sync`, commit (`caveman-commit`), and `git push`.**
