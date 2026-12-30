# Feature Specification: Login Page MISA AMIS UX

**Feature Branch**: `022-login-page-misa-amis-ux`  
**Created**: 2026-12-30  
**Status**: Draft  
**Input**: Upgrade `frontend/src/pages/LoginPage.tsx` to a clean, responsive MISA AMIS-inspired login screen (Slate `#f8fafc` + Indigo `#4f46e5`, brand header, statutory compliance pill, inline Zod field validation, and `401`/`429` error `Alert` mapping) backed by `POST /api/v1/auth/login`.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - MISA AMIS-Inspired Login Screen & Inline Validation (Priority: P1)

As a Firm Accountant or Administrator, I want the login screen to present a clear, trustworthy Vietnamese accounting service brand (`MoneyFlow Kế toán`), statutory regime badge (`TT99/2025 · TT133/2016 · Luật 88/2015`), and inline field validation when submitting empty credentials.

**Why this priority**: Login is the entry point to the multi-tenant accounting workspace and sets user trust without adding unbacked/fake OAuth or QR controls.

**Independent Test**: Render `<LoginPage onSuccess={() => {}} />` in Vitest (`renderToStaticMarkup`) and verify brand header, statutory pill, `Tên đăng nhập`, `Mật khẩu`, `Đăng nhập` button, and admin-provisioned notice.

**Acceptance Scenarios**:

1. **Given** an unauthenticated user opening `/login`, **When** `LoginPage` renders, **Then** it displays the top brand bar (`MoneyFlow Kế toán` + `TT99/2025 · TT133/2016 · Luật 88/2015`) and a centered `420px` elevated login card.
2. **Given** empty `Tên đăng nhập` or `Mật khẩu`, **When** clicking `Đăng nhập`, **Then** inline Zod validation errors appear below the respective fields and `authApi.login` is not called.

---

### User Story 2 - Explicit `401` & `429` Rate-Limit Error Mapping (Priority: P1)

As a user entering incorrect credentials, I want clear Vietnamese error alerts distinguishing invalid credentials (`401`) from temporary rate-limit lockouts (`429` after 5 failed attempts).

**Independent Test**: Unit-test `mapLoginError` in `LoginPage.test.tsx` with `ApiClientError(401, ...)` and `ApiClientError(429, ...)` and verify live in browser.

**Acceptance Scenarios**:

1. **Given** `POST /api/v1/auth/login` returns `401`, **When** `mapLoginError` handles it, **Then** it displays `Sai tên đăng nhập hoặc mật khẩu`.
2. **Given** `POST /api/v1/auth/login` returns `429`, **When** `mapLoginError` handles it, **Then** it displays a temporary lockout notice advising the user to retry later.

---

### Edge Cases

- **No unbacked buttons:** Do not render QR login, Google SSO, Forgot Password, or Self-Signup links because no backend endpoints exist for them.
- **Mobile viewport:** Card uses `maxWidth: 420`, `width: '100%'` inside a padded container so it never overflows on 375px screens.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `LoginPage.tsx` MUST render the Slate `#f8fafc` + Indigo `#4f46e5` MISA AMIS-inspired layout with top brand bar, statutory pill (`TT99/2025 · TT133/2016 · Luật 88/2015`), and `420px` elevated card.
- **FR-002**: `LoginPage.tsx` MUST validate `username` and `password` via `zod`, showing inline `Form.Item` `validateStatus="error"` + `help` messages.
- **FR-003**: `LoginPage.tsx` MUST export `mapLoginError(err: unknown): string` mapping `ApiClientError` `401` and `429` statuses to clear Vietnamese messages.
- **FR-004**: `LoginPage.test.tsx` MUST verify DOM rendering (`renderToStaticMarkup`) and `mapLoginError` behavior via `npm test`.

## Success Criteria *(mandatory)*

- **SC-001**: `npm test` and `npm run build` in `frontend/` pass with 0 errors.
- **SC-002**: Live browser verification confirms `/login` rendering, `401` error alert on bad credentials, and successful login (`chief_dev` / `DevPass@2026`).
