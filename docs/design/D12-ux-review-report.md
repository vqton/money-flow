# D12 — UX Review Report

1. **Chief Accountant Perspective:** `Nợ = Có` live validation, immutable posted vouchers (reverse-only), closed-period lock, and Inventory-to-GL (`156`) reconciliation are explicitly surfaced.
2. **Accounting Service Provider Perspective:** Two-plane separation (`FIRM-*` vs `ACC-*`) prevents cross-client data leakage; top-bar Client + Period context is unmistakable.
3. **Daily Operator Perspective:** Max 2-level sidebar, keyboard-friendly `VoucherLineEditor`, and Drawer-based Master Data entry minimize clicks.
4. **QA Analyst Perspective:** Every list/form/report defines Loading, Empty, Error, and Validation states; `queryClient.clear()` enforced on client switch.
