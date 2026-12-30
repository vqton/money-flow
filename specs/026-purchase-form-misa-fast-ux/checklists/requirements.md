# Specification Quality Checklist: Mua hàng Hybrid MISA AMIS + FAST Business UX

- [x] Zero backend changes (`purchase_invoice.rs` & `einvoice_xml.rs` already exist)
- [x] Preserves `computePurchasePreviewScaled`, `computePurchaseLinesPreviewScaled`, `BigInt` scale 4, and `idempotency_key` rotation in `onSuccess`
- [x] Precomputed `_rowKey`, `optionFilterProp="label"`, `useQuery` error `Alert`, `<Statistic formatter={(v) => String(v)}>`
- [x] Client-switch `key` on `WorkspacePage.tsx`
