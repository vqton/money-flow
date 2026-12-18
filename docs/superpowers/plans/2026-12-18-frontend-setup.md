# Frontend (`frontend/`) Setup Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Scaffold `frontend/` with **React + TypeScript + Vite + Ant Design (`vi_VN`) + TanStack Query + React Router + React Hook Form + Zod**, wired to the `accounting` Actix Web backend (`/api/v1/*`) with safe client-switching cache invalidation.

**Architecture:** SPA served on `127.0.0.1:5173` in dev (proxying `/api` and `/health` to `127.0.0.1:8080`). Server state managed by TanStack Query; `queryClient.clear()` executed on client switch and logout so no client data ever leaks across companies.

**Tech Stack:** React 19, TypeScript, Vite, Ant Design 5 (`vi_VN`), `@tanstack/react-query`, `react-router-dom`, `react-hook-form`, `zod`, `vitest`.

## Global Constraints

- Vietnamese-first UI (`vi_VN` locale), desktop-first accounting layout.
- Backend is sole authorization & calculation authority (never compute GL/inventory totals in TS).
- Run `npm test`, `npm run build` (and `tsc --noEmit`) before `/requesting-code-review` and `git sync`.

---

### Task 1: Scaffold `frontend/` & Vite Proxy

**Files:**
- Create: `frontend/package.json`
- Create: `frontend/tsconfig.json`
- Create: `frontend/vite.config.ts`
- Create: `frontend/index.html`

- [ ] **Step 1:** Create `package.json` with `react`, `react-dom`, `antd`, `@tanstack/react-query`, `react-router-dom`, `react-hook-form`, `zod`, `vite`, `@vitejs/plugin-react`, `typescript`, `vitest`.
- [ ] **Step 2:** Configure `vite.config.ts` with `/api` and `/health` proxy to `http://127.0.0.1:8080`.
- [ ] **Step 3:** Run `npm install` (with `node.exe` in `PATH`).

---

### Task 2: API Client, Auth & Client-Switch Shell

**Files:**
- Create: `frontend/src/api/client.ts`
- Create: `frontend/src/App.tsx`
- Create: `frontend/src/main.tsx`
- Create: `frontend/src/pages/LoginPage.tsx`
- Create: `frontend/src/pages/WorkspacePage.tsx`
- Create: `frontend/src/api/client.test.ts`

- [ ] **Step 1:** Implement `apiFetch` (`credentials: 'include'`) and typed endpoints (`/api/v1/auth/{login,logout,me}`, `/api/v1/firm/clients`, `/switch`).
- [ ] **Step 2:** Implement `LoginPage` (React Hook Form + Zod) and `WorkspacePage` (Ant Design `Layout`, active client selector that calls `queryClient.clear()` on switch).
- [ ] **Step 3:** Add Vitest unit test for `apiFetch` error handling and run `npm test`, `npx tsc --noEmit`, `npm run build`.
