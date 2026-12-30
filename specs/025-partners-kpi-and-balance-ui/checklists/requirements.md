# Specification Quality Checklist: Partners KPI & Live AR/AP Balance Grid

- [x] Zero backend changes (`treasuryApi.arApSummary()` already exists)
- [x] Preserves strict `CUSTOMER` (`131`) vs `SUPPLIER` (`331`) separation
- [x] Zero-float `BigInt`, precomputed `_rowKey`, `<Statistic formatter={(v) => String(v)}>`, `useQuery` error `Alert`
- [x] Client-switch `key` on `WorkspacePage.tsx`
