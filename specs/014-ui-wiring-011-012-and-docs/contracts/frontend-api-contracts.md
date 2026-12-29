# Frontend-to-Backend API Contracts: `014-ui-wiring-011-012-and-docs`

All endpoints below already exist on the Actix Web backend (`docs/api/openapi.yaml`); this feature wires typed TypeScript clients and UI flows to them.

| Feature Area | Method & Path | Typed Client Method | Auth / Header Rules |
|---|---|---|---|
| Asset Disposal | `POST /api/v1/assets/{id}/dispose` | `assetsApi.disposeAsset(id, payload)` | Session cookie + `X-Client-Context`; returns `201` (or `200` on idempotent replay), `422` on closed period/disposed asset |
| Disposal History | `GET /api/v1/assets/disposals` | `assetsApi.listDisposals()` | Session cookie + `X-Client-Context` |
| AR Multi-Currency Receipt | `POST /api/v1/treasury/ar/receipts` | `treasuryApi.recordArReceipt(payload)` | Session cookie + `X-Client-Context`; `currency_code`, `exchange_rate` |
| AP Multi-Currency Payment | `POST /api/v1/treasury/ap/payments` | `treasuryApi.recordApPayment(payload)` | Session cookie + `X-Client-Context`; `currency_code`, `exchange_rate` |
| Annual CIT XML (`03/TNDN`) | `GET /api/v1/reports/htkk/cit-03tndn?year={YYYY}` | `taxApi.downloadHtkkCit03TndnXml(taxYear)` | Session cookie + `X-Client-Context`; UTF-8 XML attachment download |
| Annual PIT XML (`05/QTT-TNCN`) | `GET /api/v1/reports/htkk/pit-05qtt?year={YYYY}` | `taxApi.downloadHtkkPit05QttXml(taxYear)` | Session cookie + `X-Client-Context`; UTF-8 XML attachment download |
| Client Backup Export | `POST /api/v1/ops/backup` | `opsApi.exportBackup()` | Admin only (`is_system_admin`); returns `ClientBackupBundleDto` |
| Client Backup Verify | `POST /api/v1/ops/backup/verify` | `opsApi.verifyBackup(bundle)` | Admin only (`is_system_admin`); verifies SHA-256 & MST |
| Client Backup Restore | `POST /api/v1/ops/backup/restore` | `opsApi.restoreBackup(bundle)` | Admin only (`is_system_admin`); requires empty target DB + matching MST |
