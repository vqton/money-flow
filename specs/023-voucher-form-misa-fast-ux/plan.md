# Implementation Plan: Lập chứng từ Hybrid MISA AMIS + FAST Business + XML HĐĐT (`023-voucher-form-misa-fast-ux`)

**Branch**: `023-voucher-form-misa-fast-ux` | **Date**: 2026-12-30 | **Spec**: [spec.md](file:///d:/money-flow/specs/023-voucher-form-misa-fast-ux/spec.md)

## Summary

Upgrade `frontend/src/pages/gl/VoucherFormPage.tsx` to the hybrid MISA AMIS 70/30 header + KPI strip + FAST Business separate `Nợ / Có` grid with:
1. **"Nạp từ XML HĐĐT"** (`tradingApi.parseEInvoiceXml(mode, xml)`) auto-filling VAT metadata + balanced `Dr/Cr` lines + duplicate invoice warning.
2. **Leaf-only COA `<Select>`** (`setupApi.listAccounts` filtered to `is_active && is_detail`).
3. **2-Tab Body** (`1. Hạch toán`, `2. Hóa đơn GTGT`) + sticky bottom bar (`Hủy`, `Ghi sổ & Thêm mới`, `Ghi sổ chứng từ`), preserving `parseDecimalScaled`, `formatScaledDecimal`, `resolvePostingPeriodStatus`, and `idempotency_key` rotation in `onSuccess`.

## File Map

- `frontend/src/api/client.ts`: Ensure `PostVoucherRequest` includes optional `invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code` (or extend type if needed).
- `frontend/src/pages/gl/VoucherFormPage.tsx`: Export pure `buildLinesFromParsedEInvoice(parsed, regimeCode)` helper + upgraded UI.
- `frontend/src/pages/gl/VoucherFormPage.test.tsx`: Preserve all 7 existing tests + add DOM tests for XML import bar, leaf-only COA filtering, and `buildLinesFromParsedEInvoice` (`INPUT` & `OUTPUT` balanced `BigInt` equilibrium).
