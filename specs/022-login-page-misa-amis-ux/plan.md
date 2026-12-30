# Implementation Plan: Login Page MISA AMIS UX (`022-login-page-misa-amis-ux`)

**Branch**: `022-login-page-misa-amis-ux` | **Date**: 2026-12-30 | **Spec**: [spec.md](file:///d:/money-flow/specs/022-login-page-misa-amis-ux/spec.md)

## Summary

Upgrade `frontend/src/pages/LoginPage.tsx` to a MISA AMIS-inspired login screen (Slate `#f8fafc` + Indigo `#4f46e5` branding, `TT99/2025 · TT133/2016 · Luật 88/2015` tag, centered `420px` card, inline Zod field validation, and `mapLoginError` handling `401`/`429`), with Vitest behavioral DOM tests (`LoginPage.test.tsx`), `/requesting-code-review`, and live browser verification.

## Technical Context

- **Frontend Stack**: React 19, TypeScript, Ant Design 5, `react-hook-form`, `zod`, Vitest (`renderToStaticMarkup`).
- **Backend Dependency**: None (`POST /api/v1/auth/login` already sets HttpOnly session cookie and enforces 5-failure rate limit `429`).
- **UI Standard**: `.agents/rules/accounting-ui-standard.md` + `GEMINI.md §4` (honest UI: zero unbacked QR/OAuth/self-signup buttons; responsive `maxWidth: 420`, `width: '100%'`).

## Project Structure

- `frontend/src/pages/LoginPage.test.tsx` (NEW): Vitest DOM rendering + `mapLoginError` (`401`, `429`, generic) unit tests.
- `frontend/src/pages/LoginPage.tsx` (MODIFIED): Export `mapLoginError`, inline `Form.Item` Zod validation (`validateStatus`/`help`), MISA AMIS-inspired layout & Indigo `#4f46e5` styling.
