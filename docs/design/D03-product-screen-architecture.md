# D03 — Product Screen Architecture

## 1. Two-Plane Architecture

The application is strictly divided into two operating planes sharing one authenticated shell:

1. **Firm Control Plane (`FIRM-*`)**: Manages the accounting service provider's own operations — client registry, onboarding, database provisioning, connection health, and firm-level audit. Never exposes client accounting vouchers.
2. **Client Accounting Plane (`ACC-*`)**: Manages the accounting work of a single active client company (`MST`-identified). Requires an active client context and an open/selected accounting period.

## 2. Context & Isolation Rules

- **Unmistakable Context Bar:** Every Client Accounting screen displays:
  - Active Client Name + `MST` (Tax Code)
  - Active Accounting Period (e.g., `Kỳ 12/2026 — Đang mở` or `Đã khóa`)
  - Applicable Accounting Regime badge (e.g., `TT 99/2025/TT-BTC` or `TT 133/2016/TT-BTC`)
- **Safe Client Switching:**
  - Switching clients via the top-bar selector clears all TanStack Query caches (`queryClient.clear()`), cancels pending client-scoped requests, revalidates server-side access, and navigates to `ACC-DASH-001` (or prompts if dirty form state exists).
- **Capability-Driven Navigation:**
  - Trading modules (Warehouses, Inventory, Purchasing, Sales) appear when Trading capability is enabled.
  - Construction (`ACC-CON-*`) and Services (`ACC-SVC-*`) menus remain hidden unless enabled for that client.

## 3. Navigation & Layout Principles

- **Desktop-First (1440×900 baseline):** Fixed left sidebar (240px, collapsible to 64px), top context bar (56px), scrollable main content area with breadcrumb + page header + action toolbar.
- **Max 2 Menu Levels:** Top-level module group → direct screen link (no deep 3–4 level nesting).
- **Keyboard-First Accounting Entry:** Tab/Enter navigation across voucher line grids, `Ctrl+S` (Save Draft), `Ctrl+Enter` (Post).
