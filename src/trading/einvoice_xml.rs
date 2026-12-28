//! Vietnamese E-Invoice XML Parser (NĐ 123/2020/NĐ-CP & TT 78/2021/TT-BTC `<HDon>`).

use crate::{
    accounting_core::context::ActiveClient, config::AppConfig, error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, post, web};
use chrono::NaiveDate;
use quick_xml::{Reader, events::Event};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::str::FromStr;

const MAX_XML_BYTES: usize = 5 * 1024 * 1024;

/// Request payload to parse a Vietnamese `<HDon>` e-invoice XML.
#[derive(Debug, Deserialize)]
pub struct ParseEInvoiceRequest {
    /// `INPUT` (Purchase/Expense) or `OUTPUT` (Sales).
    pub mode: String,
    /// Raw UTF-8 XML content (max 5 MiB).
    pub xml_content: String,
}

/// Seller or Buyer party extracted from `<NBan>` / `<NMua>`.
#[derive(Debug, Clone, Serialize, Default, PartialEq, Eq)]
pub struct EInvoicePartyDto {
    /// Tax code (`MST`).
    pub tax_code: String,
    /// Legal name (`Ten`).
    pub name: String,
    /// Address (`DChi`).
    pub address: String,
}

/// Line item extracted from `<DSHHDVu>/<HHDVu>`.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct EInvoiceLineDto {
    /// 1-based line number.
    pub line_no: usize,
    /// Item or service description (`THHDVu`).
    pub item_name: String,
    /// Unit of measure (`DVTinh`).
    pub uom: String,
    /// Quantity (`SLuong`).
    pub qty: Decimal,
    /// Unit price (`DGia`).
    pub unit_price: Decimal,
    /// Normalized VAT rate (`"0.10"`, `"0.08"`, `"0.05"`, `"0"`, or `"KCT"`).
    pub vat_rate: String,
    /// Line net amount (`ThTien`).
    pub net_amount: Decimal,
    /// Line VAT amount (`TThue`, computed if omitted).
    pub vat_amount: Decimal,
}

/// Non-persistent preview returned by `POST /api/v1/trading/einvoice/parse`.
#[derive(Debug, Serialize)]
pub struct ParsedEInvoiceDto {
    /// `INPUT` or `OUTPUT`.
    pub mode: String,
    /// Combined invoice serial (`KHMSHDon` + `KHHDon`).
    pub invoice_serial: String,
    /// Invoice number (`SHDon`).
    pub invoice_no: String,
    /// Invoice issue date (`NLap`).
    pub invoice_date: NaiveDate,
    /// Currency code (`DVTTe`, defaults to `VND`).
    pub currency_code: String,
    /// Seller (`NBan`).
    pub seller: EInvoicePartyDto,
    /// Buyer (`NMua`).
    pub buyer: EInvoicePartyDto,
    /// Whether counterparty `MST` matched an existing partner.
    pub partner_matched: bool,
    /// Matched supplier/customer ID.
    pub matched_partner_id: Option<i64>,
    /// Matched supplier/customer name.
    pub matched_partner_name: Option<String>,
    /// Existing active duplicate voucher ID (excluding `REVERSED`/`FULL_REVERSAL`).
    pub duplicate_voucher_id: Option<i64>,
    /// Existing active duplicate voucher number.
    pub duplicate_voucher_number: Option<String>,
    /// Parsed invoice lines.
    pub lines: Vec<EInvoiceLineDto>,
    /// Total net amount (`TgTCThue`).
    pub total_net: Decimal,
    /// Total VAT amount (`TgTThue`).
    pub total_vat: Decimal,
    /// Total gross amount (`TgTTTBSo`).
    pub total_gross: Decimal,
}

#[derive(Debug, Default)]
struct RawHDon {
    khmshdon: String,
    khhdon: String,
    shdon: String,
    nlap: String,
    dvtte: String,
    seller: EInvoicePartyDto,
    buyer: EInvoicePartyDto,
    lines: Vec<EInvoiceLineDto>,
    total_net: Option<Decimal>,
    total_vat: Option<Decimal>,
    total_gross: Option<Decimal>,
}

/// Normalizes TT 78/2021 `<TSuat>` tokens (`"10%"`, `"8%"`, `"KCT"`, etc.).
pub fn normalize_vat_rate(raw: &str) -> String {
    let t = raw.trim().to_uppercase();
    match t.as_str() {
        "10%" | "10" | "0.1" | "0.10" => "0.10".to_string(),
        "8%" | "8" | "0.08" => "0.08".to_string(),
        "5%" | "5" | "0.05" => "0.05".to_string(),
        "0%" | "0" | "0.00" => "0".to_string(),
        "KCT" | "KKKNT" | "KHONG CHIU THUE" => "KCT".to_string(),
        _ => t,
    }
}

fn parse_decimal_field(raw: &str, field: &str) -> Result<Decimal, ApiError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(Decimal::ZERO);
    }
    Decimal::from_str(trimmed)
        .map_err(|_| ApiError::UnprocessableEntity(format!("invalid decimal in <{field}>")))
}

/// Parses a Vietnamese TT 78/2021 `<HDon>` XML payload safely (XXE-disabled, <= 5 MiB).
pub fn parse_hdon_xml(mode: &str, xml_content: &str) -> Result<ParsedEInvoiceDto, ApiError> {
    if mode != "INPUT" && mode != "OUTPUT" {
        return Err(ApiError::UnprocessableEntity(
            "mode must be INPUT or OUTPUT".to_string(),
        ));
    }
    if xml_content.len() > MAX_XML_BYTES {
        return Err(ApiError::UnprocessableEntity(
            "XML payload exceeds 5 MiB limit".to_string(),
        ));
    }

    let cleaned = xml_content.trim_start_matches('\u{feff}').trim();
    if cleaned.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "xml_content must not be empty".to_string(),
        ));
    }

    let mut reader = Reader::from_str(cleaned);
    reader.config_mut().trim_text(true);

    let mut stack: Vec<String> = Vec::new();
    let mut raw = RawHDon::default();
    let mut saw_hdon = false;
    let mut cur_line_name = String::new();
    let mut cur_line_uom = String::new();
    let mut cur_line_qty = Decimal::ZERO;
    let mut cur_line_price = Decimal::ZERO;
    let mut cur_line_vat_rate = String::new();
    let mut cur_line_net = Decimal::ZERO;
    let mut cur_line_vat: Option<Decimal> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if tag == "HDon" {
                    saw_hdon = true;
                } else if tag == "HHDVu" {
                    cur_line_name.clear();
                    cur_line_uom.clear();
                    cur_line_qty = Decimal::ZERO;
                    cur_line_price = Decimal::ZERO;
                    cur_line_vat_rate.clear();
                    cur_line_net = Decimal::ZERO;
                    cur_line_vat = None;
                }
                stack.push(tag);
            }
            Ok(Event::Text(e)) => {
                let text = e
                    .unescape()
                    .map_err(|err| ApiError::UnprocessableEntity(format!("malformed XML: {err}")))?
                    .into_owned();
                let current = stack.last().map(String::as_str).unwrap_or("");
                let parent = stack.iter().rev().nth(1).map(String::as_str).unwrap_or("");

                match (parent, current) {
                    ("TTChung", "KHMSHDon") => raw.khmshdon = text,
                    ("TTChung", "KHHDon") => raw.khhdon = text,
                    ("TTChung", "SHDon") => raw.shdon = text,
                    ("TTChung", "NLap") => raw.nlap = text,
                    ("TTChung", "DVTTe") => raw.dvtte = text,
                    ("NBan", "MST") => raw.seller.tax_code = text,
                    ("NBan", "Ten") => raw.seller.name = text,
                    ("NBan", "DChi") => raw.seller.address = text,
                    ("NMua", "MST") => raw.buyer.tax_code = text,
                    ("NMua", "Ten") => raw.buyer.name = text,
                    ("NMua", "DChi") => raw.buyer.address = text,
                    ("HHDVu", "THHDVu") => cur_line_name = text,
                    ("HHDVu", "DVTinh") => cur_line_uom = text,
                    ("HHDVu", "SLuong") => cur_line_qty = parse_decimal_field(&text, "SLuong")?,
                    ("HHDVu", "DGia") => cur_line_price = parse_decimal_field(&text, "DGia")?,
                    ("HHDVu", "TSuat") => cur_line_vat_rate = normalize_vat_rate(&text),
                    ("HHDVu", "ThTien") => cur_line_net = parse_decimal_field(&text, "ThTien")?,
                    ("HHDVu", "TThue") => cur_line_vat = Some(parse_decimal_field(&text, "TThue")?),
                    ("TToan", "TgTCThue") => {
                        raw.total_net = Some(parse_decimal_field(&text, "TgTCThue")?)
                    }
                    ("TToan", "TgTThue") => {
                        raw.total_vat = Some(parse_decimal_field(&text, "TgTThue")?)
                    }
                    ("TToan", "TgTTTBSo") => {
                        raw.total_gross = Some(parse_decimal_field(&text, "TgTTTBSo")?)
                    }
                    _ => {}
                }
            }
            Ok(Event::End(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if tag == "HHDVu" {
                    let rate_dec = Decimal::from_str(&cur_line_vat_rate).unwrap_or(Decimal::ZERO);
                    let vat_amt =
                        cur_line_vat.unwrap_or_else(|| (cur_line_net * rate_dec).round_dp(0));
                    raw.lines.push(EInvoiceLineDto {
                        line_no: raw.lines.len() + 1,
                        item_name: cur_line_name.clone(),
                        uom: cur_line_uom.clone(),
                        qty: cur_line_qty,
                        unit_price: cur_line_price,
                        vat_rate: if cur_line_vat_rate.is_empty() {
                            "0".to_string()
                        } else {
                            cur_line_vat_rate.clone()
                        },
                        net_amount: cur_line_net,
                        vat_amount: vat_amt,
                    });
                }
                stack.pop();
            }
            Ok(Event::Eof) => break,
            Err(e) => {
                return Err(ApiError::UnprocessableEntity(format!(
                    "malformed e-invoice XML: {e}"
                )));
            }
            _ => {}
        }
    }

    if !saw_hdon {
        return Err(ApiError::UnprocessableEntity(
            "XML is missing required <HDon> root element".to_string(),
        ));
    }

    let nlap_date_part = raw.nlap.trim().get(..10).unwrap_or(raw.nlap.trim());
    let invoice_date = NaiveDate::parse_from_str(nlap_date_part, "%Y-%m-%d").map_err(|_| {
        ApiError::UnprocessableEntity("missing or invalid <NLap> (YYYY-MM-DD)".to_string())
    })?;

    let invoice_serial = format!("{}{}", raw.khmshdon.trim(), raw.khhdon.trim());
    let invoice_no = raw.shdon.trim().to_string();
    if invoice_serial.is_empty() || invoice_no.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "missing <KHHDon> or <SHDon>".to_string(),
        ));
    }

    let sum_net: Decimal = raw.lines.iter().map(|l| l.net_amount).sum();
    let sum_vat: Decimal = raw.lines.iter().map(|l| l.vat_amount).sum();
    let total_net = raw.total_net.unwrap_or(sum_net);
    let total_vat = raw.total_vat.unwrap_or(sum_vat);
    let total_gross = raw.total_gross.unwrap_or(total_net + total_vat);

    Ok(ParsedEInvoiceDto {
        mode: mode.to_string(),
        invoice_serial,
        invoice_no,
        invoice_date,
        currency_code: if raw.dvtte.trim().is_empty() {
            "VND".to_string()
        } else {
            raw.dvtte.trim().to_uppercase()
        },
        seller: raw.seller,
        buyer: raw.buyer,
        partner_matched: false,
        matched_partner_id: None,
        matched_partner_name: None,
        duplicate_voucher_id: None,
        duplicate_voucher_number: None,
        lines: raw.lines,
        total_net,
        total_vat,
        total_gross,
    })
}

/// Parses a TT 78/2021 `<HDon>` XML, matches counterparty by `MST`, and checks active duplicates.
#[post("/api/v1/trading/einvoice/parse")]
pub async fn parse_einvoice(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<ParseEInvoiceRequest>,
) -> Result<HttpResponse, ApiError> {
    let mode = body.mode.trim().to_uppercase();
    let mut parsed = parse_hdon_xml(&mode, &body.xml_content)?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let target_mst = if mode == "INPUT" {
        parsed.seller.tax_code.trim().to_string()
    } else {
        parsed.buyer.tax_code.trim().to_string()
    };

    if !target_mst.is_empty() {
        let partner: Option<(i64, String)> = if mode == "INPUT" {
            sqlx::query_as(
                "SELECT id, name FROM suppliers WHERE company_id = $1 AND tax_code = $2 LIMIT 1",
            )
            .bind(&client.company_id)
            .bind(&target_mst)
            .fetch_optional(&client.pool)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?
        } else {
            sqlx::query_as(
                "SELECT id, name FROM customers WHERE company_id = $1 AND tax_code = $2 LIMIT 1",
            )
            .bind(&client.company_id)
            .bind(&target_mst)
            .fetch_optional(&client.pool)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?
        };
        if let Some((pid, pname)) = partner {
            parsed.partner_matched = true;
            parsed.matched_partner_id = Some(pid);
            parsed.matched_partner_name = Some(pname);
        }

        let dup: Option<(i64, String)> = sqlx::query_as(
            "SELECT id, voucher_number
             FROM vouchers
             WHERE company_id = $1
               AND partner_tax_code = $2
               AND invoice_serial = $3
               AND invoice_no = $4
               AND status = 'POSTED'
               AND COALESCE(correction_type, '') <> 'FULL_REVERSAL'
             LIMIT 1",
        )
        .bind(&client.company_id)
        .bind(&target_mst)
        .bind(&parsed.invoice_serial)
        .bind(&parsed.invoice_no)
        .fetch_optional(&client.pool)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        if let Some((vid, vnum)) = dup {
            parsed.duplicate_voucher_id = Some(vid);
            parsed.duplicate_voucher_number = Some(vnum);
        }
    }

    Ok(HttpResponse::Ok().json(parsed))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_HDON: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<HDon>
  <DLHDon>
    <TTChung>
      <KHMSHDon>1</KHMSHDon>
      <KHHDon>C26TAA</KHHDon>
      <SHDon>0000123</SHDon>
      <NLap>2026-12-15</NLap>
      <DVTTe>VND</DVTTe>
    </TTChung>
    <NDHDon>
      <NBan>
        <Ten>Công ty Bán Hàng</Ten>
        <MST>0101234567</MST>
        <DChi>Hà Nội</DChi>
      </NBan>
      <NMua>
        <Ten>Công ty Mua Hàng</Ten>
        <MST>0309999888</MST>
        <DChi>TP.HCM</DChi>
      </NMua>
      <DSHHDVu>
        <HHDVu>
          <THHDVu>Laptop Dell</THHDVu>
          <DVTinh>Cái</DVTinh>
          <SLuong>2</SLuong>
          <DGia>15000000.50</DGia>
          <TSuat>8%</TSuat>
          <ThTien>30000001</ThTien>
        </HHDVu>
      </DSHHDVu>
      <TToan>
        <TgTCThue>30000001</TgTCThue>
        <TgTThue>2400000</TgTThue>
        <TgTTTBSo>32400001</TgTTTBSo>
      </TToan>
    </NDHDon>
  </DLHDon>
</HDon>"#;

    #[test]
    fn parses_standard_hdon_xml_with_exact_decimal() {
        let parsed = parse_hdon_xml("INPUT", SAMPLE_HDON).expect("parsed");
        assert_eq!(parsed.invoice_serial, "1C26TAA");
        assert_eq!(parsed.invoice_no, "0000123");
        assert_eq!(
            parsed.invoice_date,
            NaiveDate::from_ymd_opt(2026, 12, 15).expect("d")
        );
        assert_eq!(parsed.seller.tax_code, "0101234567");
        assert_eq!(parsed.buyer.tax_code, "0309999888");
        assert_eq!(parsed.lines.len(), 1);
        assert_eq!(parsed.lines[0].vat_rate, "0.08");
        assert_eq!(
            parsed.lines[0].unit_price,
            Decimal::from_str("15000000.50").expect("dec")
        );
        assert_eq!(parsed.total_vat, Decimal::new(2_400_000, 0));
    }

    #[test]
    fn rejects_malformed_missing_hdon_and_oversized_xml() {
        assert!(parse_hdon_xml("INPUT", "<Other/>").is_err());
        assert!(parse_hdon_xml("INPUT", "<HDon><broken").is_err());
        let big = "a".repeat(MAX_XML_BYTES + 1);
        assert!(parse_hdon_xml("INPUT", &big).is_err());
        assert_eq!(normalize_vat_rate("KCT"), "KCT");
    }
}
