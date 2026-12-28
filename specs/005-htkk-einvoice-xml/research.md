# Research: HTKK XML Export & E-Invoice XML Import

## Decisions

1. **XML Parser & Writer Crate (`quick-xml`):**
   - **Decision:** Add `quick-xml = "0.37"` to `Cargo.toml`.
   - **Rationale:** Pure Rust, zero-C-dependency, streaming `Reader`/`Writer`, does not expand DTD/external entities (XXE-safe by construction), handles UTF-8 BOM and Vietnamese diacritics cleanly.
   - **Alternatives rejected:** `roxmltree` (read-only, no XML writer), `serde-xml-rs` (fragile on inconsistent provider `<HDon>` optional tags).

2. **E-Invoice Upload Transport:**
   - **Decision:** `POST /api/v1/trading/einvoice/parse` accepts JSON `{ "mode": "INPUT" | "OUTPUT", "xml_content": "..." }` capped at 5 MB (`5 * 1024 * 1024` bytes).
   - **Rationale:** Avoids extra `actix-multipart` dependency; frontend reads `.xml` via `file.text()` and posts standard JSON through existing `apiFetch` with `X-Client-Context`.

3. **Vietnamese `<HDon>` (NĐ 123/2020 & TT 78/2021) Normalization:**
   - **Header tags:** `<TTChung>` -> `<KHMSHDon>` + `<KHHDon>` -> combined `invoice_serial` (`{KHMSHDon}{KHHDon}`), `<SHDon>` -> `invoice_no`, `<NLap>` -> `invoice_date` (`YYYY-MM-DD`), `<DVTTe>` -> currency.
   - **Party tags:** `<NDHDon>/<NBan>` (seller) and `<NDHDon>/<NMua>` (buyer) -> `<MST>`, `<Ten>`, `<DChi>`.
   - **Line tags:** `<DSHHDVu>/<HHDVu>` -> `<THHDVu>` (name), `<DVTinh>` (uom), `<SLuong>` (qty), `<DGia>` (unit_price), `<TLCKhau>`/`<STCKhau>` (discount), `<TSuat>` (`"10%"` -> `"0.10"`, `"8%"` -> `"0.08"`, `"5%"` -> `"0.05"`, `"0%"` -> `"0"`, `"KCT"`/`"KKKNT"` -> `"KCT"`), `<ThTien>` (net line amount), `<TThue>` (if present).
   - **Totals:** `<TToan>` -> `<TgTCThue>` (net), `<TgTThue>` (vat), `<TgTTTBSo>` (gross). All parsed directly to `rust_decimal::Decimal`.

4. **HTKK 5.x XML Structure:**
   - **Envelope:** `<HSoThueDTu><HSoKhaiThue><TTinChung><TTinTKhai>...</TTinTKhai><NNT>...</NNT></TTinChung><CTieuTKhaiChinh>...</CTieuTKhaiChinh><PLuc>...</PLuc></HSoKhaiThue></HSoThueDTu>`.
   - **01/GTGT:** Supports `period_code` (`YYYY-MM` or `YYYY-QN` quarter). Aggregates `POSTED` + `REVERSED` (`FULL_REVERSAL` nets to 0).
   - **BCTC:** Exports `B 01-DN` + `B 02-DN` (+ `B 03-DN` summary) for `as_of` / `fiscal_year`; rejects unbalanced `B 01-DN` with `422`.

5. **Database Schema Impact:**
   - **Decision:** Zero new SQL migrations required. Reuses `vouchers` (`invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code`, `status`, `correction_type`) and `customers`/`suppliers` (`tax_code`).
