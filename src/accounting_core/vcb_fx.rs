//! Vietcombank Open Exchange Rate API adapter & exact-Decimal parser (TT 99/2025/TT-BTC Art. 4).

use crate::{error::ApiError, firm::auth::AuthenticatedUser};
use actix_web::{HttpResponse, get, web};
use chrono::{Duration as ChronoDuration, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::{str::FromStr, sync::LazyLock, time::Duration};

const VCB_API_URL: &str = "https://www.vietcombank.com.vn/api/exchangerates";

static VCB_HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
});

/// Query parameter for `GET /api/v1/accounting/exchange-rates/vcb`.
#[derive(Debug, Deserialize)]
pub struct VcbRatesQuery {
    /// Target date (`YYYY-MM-DD`); defaults to current UTC date when omitted.
    pub date: Option<NaiveDate>,
}

/// Normalized Vietcombank exchange rate quote using exact [`Decimal`] values.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct VcbRateQuoteDto {
    /// ISO currency code (`USD`, `EUR`, `JPY`, ...).
    pub currency_code: String,
    /// Currency display name from VCB.
    pub currency_name: String,
    /// Cash buying rate (`Mua tiền mặt`).
    pub buy_cash: Option<Decimal>,
    /// Transfer buying rate (`Mua chuyển khoản`).
    pub buy_transfer: Option<Decimal>,
    /// Selling rate (`Bán ra`).
    pub sell: Option<Decimal>,
    /// Average of `buy_transfer` and `sell` rounded to integer VND (`round_dp(0)`).
    pub average_rate: Option<Decimal>,
}

/// Response payload for `GET /api/v1/accounting/exchange-rates/vcb`.
#[derive(Debug, Serialize)]
pub struct VcbExchangeRatesResponseDto {
    /// Effective date (`YYYY-MM-DD`).
    pub date: NaiveDate,
    /// Upstream source identifier (`"VIETCOMBANK"`).
    pub source: String,
    /// Parsed currency quotes sorted by `currency_code ASC`.
    pub rates: Vec<VcbRateQuoteDto>,
}

#[derive(Debug, Deserialize)]
struct VcbUpstreamEnvelope {
    #[serde(alias = "Data", default)]
    data: Option<Vec<VcbUpstreamItem>>,
}

#[derive(Debug, Deserialize)]
struct VcbUpstreamItem {
    #[serde(alias = "currencyCode", alias = "CurrencyCode", default)]
    currency_code: String,
    #[serde(alias = "currencyName", alias = "CurrencyName", default)]
    currency_name: String,
    #[serde(alias = "cash", alias = "Buy", default)]
    cash: Option<String>,
    #[serde(alias = "transfer", alias = "Transfer", default)]
    transfer: Option<String>,
    #[serde(alias = "sell", alias = "Sell", default)]
    sell: Option<String>,
}

/// Parses a Vietcombank formatted rate string (e.g. `"25,450.00"` or `"-"`) into `Option<Decimal>`.
pub fn parse_vcb_decimal(raw: Option<&str>) -> Option<Decimal> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() || trimmed == "-" {
        return None;
    }
    let normalized = trimmed.replace(',', "");
    Decimal::from_str(&normalized)
        .ok()
        .filter(|d| *d > Decimal::ZERO)
}

/// Parses raw Vietcombank JSON payload into sorted [`VcbRateQuoteDto`] entries using exact [`Decimal`].
pub fn parse_vcb_payload(raw_json: &str) -> Result<Vec<VcbRateQuoteDto>, ApiError> {
    let envelope: VcbUpstreamEnvelope = serde_json::from_str(raw_json)
        .map_err(|e| ApiError::BadGateway(format!("invalid Vietcombank JSON response: {e}")))?;

    let mut out: Vec<VcbRateQuoteDto> = envelope
        .data
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| {
            let code = item.currency_code.trim().to_uppercase();
            if code.is_empty() {
                return None;
            }
            let buy_cash = parse_vcb_decimal(item.cash.as_deref());
            let buy_transfer = parse_vcb_decimal(item.transfer.as_deref());
            let sell = parse_vcb_decimal(item.sell.as_deref());
            let average_rate = match (buy_transfer, sell) {
                (Some(t), Some(s)) => Some(((t + s) / Decimal::TWO).round_dp(0)),
                _ => None,
            };
            Some(VcbRateQuoteDto {
                currency_code: code,
                currency_name: item.currency_name.trim().to_string(),
                buy_cash,
                buy_transfer,
                sell,
                average_rate,
            })
        })
        .collect();

    out.sort_by(|a, b| a.currency_code.cmp(&b.currency_code));
    Ok(out)
}

/// Fetches official Vietcombank exchange rates for a date (`YYYY-MM-DD`).
/// Authenticated firm users only (`401` if unauthenticated). Offline failures return `502 Bad Gateway`.
#[get("/api/v1/accounting/exchange-rates/vcb")]
pub async fn fetch_vcb_exchange_rates(
    _user: AuthenticatedUser,
    query: web::Query<VcbRatesQuery>,
) -> Result<HttpResponse, ApiError> {
    let target_date = query
        .date
        .unwrap_or_else(|| (Utc::now() + ChronoDuration::hours(7)).date_naive());

    let url = format!("{VCB_API_URL}?date={target_date}");
    let resp = VCB_HTTP.get(&url).send().await.map_err(|e| {
        tracing::warn!(error = %e, %url, "failed to reach Vietcombank exchange rate API");
        ApiError::BadGateway(
            "Không thể kết nối API tỷ giá Vietcombank (kiểm tra mạng hoặc nhập thủ công)."
                .to_string(),
        )
    })?;

    if !resp.status().is_success() {
        let status = resp.status();
        tracing::warn!(%status, %url, "Vietcombank exchange rate API returned non-200");
        return Err(ApiError::BadGateway(format!(
            "Vietcombank API trả về mã lỗi HTTP {status}"
        )));
    }

    let body = resp.text().await.map_err(|e| {
        tracing::warn!(error = %e, %url, "failed to read Vietcombank response body");
        ApiError::BadGateway("Không đọc được dữ liệu tỷ giá Vietcombank.".to_string())
    })?;
    let rates = parse_vcb_payload(&body)?;

    Ok(HttpResponse::Ok().json(VcbExchangeRatesResponseDto {
        date: target_date,
        source: "VIETCOMBANK".to_string(),
        rates,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_vcb_payload_handles_commas_dashes_and_exact_average() {
        let payload = r#"{
            "Data": [
                {
                    "currencyCode": "usd",
                    "currencyName": "US DOLLAR",
                    "cash": "25,170.00",
                    "transfer": "25,200.00",
                    "sell": "25,500.00"
                },
                {
                    "currencyCode": "JPY",
                    "currencyName": "YEN",
                    "cash": "-",
                    "transfer": "161.25",
                    "sell": "168.75"
                }
            ]
        }"#;

        let rates = parse_vcb_payload(payload).unwrap();
        assert_eq!(rates.len(), 2);
        assert_eq!(rates[0].currency_code, "JPY");
        assert_eq!(rates[0].buy_cash, None);
        assert_eq!(rates[0].buy_transfer, Some(Decimal::new(16125, 2)));
        assert_eq!(rates[0].sell, Some(Decimal::new(16875, 2)));
        assert_eq!(rates[0].average_rate, Some(Decimal::new(165, 0)));

        assert_eq!(rates[1].currency_code, "USD");
        assert_eq!(rates[1].buy_cash, Some(Decimal::new(2517000, 2)));
        assert_eq!(rates[1].buy_transfer, Some(Decimal::new(2520000, 2)));
        assert_eq!(rates[1].sell, Some(Decimal::new(2550000, 2)));
        assert_eq!(rates[1].average_rate, Some(Decimal::new(25350, 0)));
    }

    #[test]
    fn parse_vcb_payload_handles_null_data_on_holidays() {
        assert_eq!(parse_vcb_payload(r#"{"Data": null}"#).unwrap(), vec![]);
    }

    #[actix_web::test]
    async fn fetch_vcb_exchange_rates_requires_authentication() {
        let lazy_pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://dev:123456@127.0.0.1:5432/accounting_control")
            .expect("lazy pool url");
        let app = actix_web::test::init_service(
            actix_web::App::new()
                .app_data(web::Data::new(lazy_pool))
                .service(fetch_vcb_exchange_rates),
        )
        .await;
        let req = actix_web::test::TestRequest::get()
            .uri("/api/v1/accounting/exchange-rates/vcb?date=2026-12-30")
            .to_request();
        let resp = actix_web::test::call_service(&app, req).await;
        assert_eq!(resp.status(), actix_web::http::StatusCode::UNAUTHORIZED);
    }
}
