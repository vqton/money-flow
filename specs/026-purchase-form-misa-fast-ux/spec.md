# Feature Specification: Mua hàng Hybrid MISA AMIS + FAST Business UX

**Feature Branch**: `026-purchase-form-misa-fast-ux`  
**Created**: 2026-12-30  
**Status**: Draft  
**Input**: Upgrade `frontend/src/pages/trading/PurchaseFormPage.tsx` (`ACC-TRD-001`) to the hybrid MISA AMIS 70/30 header + KPI strip + 3-tab body (`1. Hàng tiền`, `2. Thuế GTGT`, `3. Chi phí mua hàng`) + FAST Business dense `<Table>` grid with XML HĐĐT `INPUT` import, zero-float `BigInt` preview totals, date-aware period lock, and `idempotency_key` rotation in `onSuccess`.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Hybrid 70/30 Header & 3-Tab Purchase Invoice Layout (Priority: P1)

As an Accountant entering a purchase invoice (`Mua hàng / Hóa đơn mua hàng`), I want `PurchaseFormPage.tsx` to display a 70/30 header (`Nhà cung cấp 331`, `Kho nhập`, `Diễn giải`, `Ngày hạch toán`, `Tổng thanh toán` KPI) and 3 structured tabs (`1. Hàng tiền` dense `<Table>` with `Thành tiền`, `2. Thuế GTGT` with VAT rate & e-invoice metadata, `3. Chi phí mua hàng` with `freight_cost`).

**Independent Test**: Render `PurchaseFormPage` in Vitest (`renderToStaticMarkup` + mocked `useQuery`) and verify 70/30 header, `Tổng thanh toán` KPI, 3 tabs, dense `<Table>` with `_rowKey`, and error `Alert`s when master data queries fail.

### User Story 2 - XML HĐĐT `INPUT` Import, Period Lock & Idempotency (Priority: P1)

As an Accountant, I want the `Nạp từ XML HĐĐT Đầu vào` bar to call `tradingApi.parseEInvoiceXml('INPUT', xml)`, warn on `duplicate_voucher_id`, auto-fill Tab 2 VAT fields + Tab 1 item lines, lock submit on `CLOSED`/`UNMATCHED` periods via `resolvePostingPeriodStatus`, and rotate `idempotency_key` strictly inside `onSuccess`.

### Edge Cases

- **Zero-float `BigInt`:** Reuse `computePurchaseLinesPreviewScaled`, `parseDecimalScaled`, `formatScaledDecimal`, `<InputNumber stringMode>`, and `<Statistic formatter={(v) => String(v)}>`.
- **Precomputed `_rowKey` & no silent fallback:** Pass `_rowKey` on the `<Table>` and render `Alert` when `suppliersQuery`, `warehousesQuery`, or `itemsQuery` fails.
- **Client-switch `key`:** `WorkspacePage.tsx` mounts `<PurchaseFormPage key={activeClient?.company_id ?? 'none'} ... />`.

## Requirements *(mandatory)*

- **FR-001**: `PurchaseFormPage.tsx` MUST render the XML HĐĐT `INPUT` import bar, 70/30 header + `Tổng thanh toán` KPI, and 3 tabs (`1. Hàng tiền`, `2. Thuế GTGT`, `3. Chi phí mua hàng`).
- **FR-002**: `PurchaseFormPage.tsx` MUST use `<Table rowKey="_rowKey">` with `optionFilterProp="label"` on `Select`s, `BigInt` line `Thành tiền`, and preserve `computePurchaseLinesPreviewScaled` & `computePurchasePreviewScaled`.
- **FR-003**: `WorkspacePage.tsx` MUST key `<PurchaseFormPage key={activeClient?.company_id ?? 'none'} />`.
- **FR-004**: `TradingForms.test.tsx` MUST verify `PurchaseFormPage` loading, error `Alert`, closed-period warning, and 3-tab DOM rendering.

## Success Criteria *(mandatory)*

- **SC-001**: `npm test` and `npm run build` in `frontend/` pass with 0 errors.
- **SC-002**: Live browser verification confirms `Mua hàng` 3-tab layout, XML/manual entry, and `POST /api/v1/trading/purchase-invoices` (`201 Created`).
