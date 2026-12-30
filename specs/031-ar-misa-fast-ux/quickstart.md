# Quickstart Validation: AR Hub, Customer Aging Drawer & FIFO Receipt Clearing

**Feature**: `031-ar-misa-fast-ux` | **Date**: 2026-12-30

## Prerequisites

- PostgreSQL running on `:5432` with seeded demo client (`start.ps1` or `cargo run` + `npm run dev` in `frontend/`).

## 1. Automated Frontend Verification

```powershell
cd d:\money-flow\frontend
npm test
npm run build
```

Expected:
- All Vitest tests pass (including `ArApSummaryPage.test.tsx` and `CashBankFormPage.test.tsx` covering loading, success, empty, error, drawer, pre-fill, and `Tự động cấn trừ FIFO`).
- `tsc -b && vite build` exits with code 0.

## 2. Live Browser E2E Scenario

1. Open `/ar-ap` (`ACC-ARAP-001`):
   - Verify 4 KPI cards (`Tổng phải thu (131)`, `Trong hạn (0-30 ngày)`, `Quá hạn (>30 ngày)`, `Tiền ứng trước (chưa cấn trừ)`).
   - Switch to `Hóa đơn chưa thu` tab and verify unpaid customer invoices appear.
2. Click a customer row in `Phải thu theo Khách hàng (131)`:
   - Verify `CustomerArDrawer` opens with aging buckets (`0-30`, `31-60`, `61-90`, `>90`) and customer open invoices.
3. Click `Thu tiền KH này` (or `Thu tiền` on an open invoice):
   - Verify navigation to `CashBankFormPage` (`ACC-CASH-002`) with `AR_RECEIPT` and customer pre-selected.
4. Enter a lump-sum receipt amount and click `Tự động cấn trừ FIFO`:
   - Verify open invoices are filled from oldest to newest and `Đã cấn trừ` matches exact decimal math.
5. Switch client in header:
   - Verify AR Hub and Receipt form reset cleanly with zero stale customer/invoice state.
