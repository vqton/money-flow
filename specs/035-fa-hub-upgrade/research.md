# Research: Fixed Assets Hub Upgrade (`035-fa-hub-upgrade`)

## 1. Existing Fixed Assets Schema & Depreciation Engine
- **Decision**: Reuse `fixed_assets`, `asset_depreciation_runs`, `fixed_asset_disposals`, and `prepaid_expenses` in `migrations/client/0016_fixed_assets_and_prepaid.sql` (plus disposal table), and add `asset_depreciation_lines` in `migrations/client/0027_asset_depreciation_lines.sql`.
- **Rationale**: `fixed_assets` already supports `accumulated_depreciation NUMERIC(18,4) >= 0`, `CHECK (accumulated_depreciation <= original_cost)`, and `remaining_nbv GENERATED ALWAYS AS (original_cost - accumulated_depreciation) STORED`. Only `create_fixed_asset` needs an optional `opening_accumulated_depreciation` field. Meanwhile, `asset_depreciation_runs` stores only period-level totals; adding `asset_depreciation_lines` (protected by `fn_deny_run_mutation()` append-only trigger) gives exact per-asset, per-period depreciation history for `Bảng tính khấu hao chi tiết` (US3) and `Thẻ TSCĐ` (US1).
- **Alternatives considered**: Reconstructing per-period depreciation from `voucher_lines` (rejected: `voucher_lines` groups by `expense_account`, not `asset_id`).

## 2. Metadata Editing & Disposal Guard (`PATCH /api/v1/assets/fixed-assets/{id}`)
- **Decision**: Allow updating only `name`, `expense_account`, and `is_active` inside a transaction that rejects disposed assets (`422 ASSET_ALREADY_DISPOSED`) and logs `UPDATE_FIXED_ASSET` to `audit_logs`.
- **Rationale**: `original_cost`, `start_date`, `useful_life_months`, `asset_account`, and `accum_account` drive historical GL balances and depreciation math; keeping them immutable preserves audit integrity under Law 88/2015/QH13.
- **Alternatives considered**: Full PUT replacement (rejected: risks mutating historical cost after depreciation runs).

## 3. Module Size & Splitting `src/assets/mod.rs`
- **Decision**: Split `src/assets/mod.rs` (currently 678 lines) into `src/assets/{mod.rs, fixed_assets.rs, depreciation.rs, disposal.rs}` so every production `.rs` file stays under 500 lines (`AGENTS.md` §6).
- **Rationale**: Prevents exceeding the 500-line limit when adding `update_fixed_asset`, `get_fixed_asset_detail`, and `list_depreciation_schedule`.

## 4. Backup/Restore & Frontend Standards
- **Decision**: Register `asset_depreciation_lines` in `src/ops/backup.rs` table export/restore order; use `BigInt` (`parseDecimalScaled`, `formatVnd`) for all KPIs and form inputs in `AssetsPrepaidPage.tsx` and child tabs; mount `<AssetsPrepaidPage key={activeClient?.company_id ?? 'none'} ... />` in `WorkspacePage.tsx`; use `destroyOnHidden` on all new drawers/modals.
- **Rationale**: Enforces `GEMINI.md` §3–4 invariants (zero-float money, client-switch isolation, backup completeness).
