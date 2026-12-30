# Implementation Plan: Mua hàng Hybrid MISA AMIS + FAST Business UX (`026-purchase-form-misa-fast-ux`)

**Branch**: `026-purchase-form-misa-fast-ux` | **Date**: 2026-12-30 | **Spec**: [spec.md](file:///d:/money-flow/specs/026-purchase-form-misa-fast-ux/spec.md)

## File Map

- `frontend/src/pages/trading/PurchaseFormPage.tsx`: Hybrid MISA AMIS 70/30 header + `Tổng thanh toán` KPI (`<Statistic formatter={(v) => String(v)}>`), XML HĐĐT `INPUT` import bar, 3 tabs (`1. Hàng tiền` dense `<Table rowKey="_rowKey">` with `BigInt` line `Thành tiền`, `2. Thuế GTGT` with rate & editable/XML VAT fields, `3. Chi phí mua hàng` with `freight_cost`), bottom totals strip, and `Ghi sổ Hóa đơn mua hàng`.
- `frontend/src/pages/WorkspacePage.tsx`: Add `key={activeClient?.company_id ?? 'none'}` on `<PurchaseFormPage />`.
- `frontend/src/pages/trading/TradingForms.test.tsx`: Assert 3-tab labels, KPI, `Mã chống trùng`, closed-period `đã khóa`, and `masterDataError` Alert.
