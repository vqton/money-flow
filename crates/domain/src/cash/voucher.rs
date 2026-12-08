//! Cash & Bank voucher kinds, payment methods, and deterministic GL line translation (`SPEC-CASH-001`).

use std::fmt;
use std::str::FromStr;

use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

use crate::gl::{VoucherLine, validate_voucher};
use crate::{AccountingError, Money};

/// Statutory Cash & Bank voucher kinds (`PT`, `PC`, `BC`, `BN`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CashVoucherKind {
    /// Cash receipt (`PT` — *Phiếu thu*).
    Receipt,
    /// Cash payment (`PC` — *Phiếu chi*).
    Payment,
    /// Bank credit advice (`BC` — *Giấy báo Có*).
    CreditAdvice,
    /// Bank debit advice (`BN` — *Giấy báo Nợ*).
    DebitAdvice,
}

impl CashVoucherKind {
    /// Returns the statutory Vietnamese voucher type prefix (`PT`, `PC`, `BC`, `BN`).
    #[must_use]
    pub const fn voucher_type_code(self) -> &'static str {
        match self {
            Self::Receipt => "PT",
            Self::Payment => "PC",
            Self::CreditAdvice => "BC",
            Self::DebitAdvice => "BN",
        }
    }

    /// Returns `true` for outflow vouchers (`Payment` / `DebitAdvice`).
    #[must_use]
    pub const fn is_outflow(self) -> bool {
        matches!(self, Self::Payment | Self::DebitAdvice)
    }

    /// Returns the underlying payment method (`Cash` or `Bank`).
    #[must_use]
    pub const fn payment_method(self) -> PaymentMethod {
        match self {
            Self::Receipt | Self::Payment => PaymentMethod::Cash,
            Self::CreditAdvice | Self::DebitAdvice => PaymentMethod::Bank,
        }
    }
}

impl fmt::Display for CashVoucherKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.voucher_type_code())
    }
}

impl FromStr for CashVoucherKind {
    type Err = AccountingError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "PT" | "RECEIPT" => Ok(Self::Receipt),
            "PC" | "PAYMENT" => Ok(Self::Payment),
            "BC" | "CREDITADVICE" | "CREDIT_ADVICE" => Ok(Self::CreditAdvice),
            "BN" | "DEBITADVICE" | "DEBIT_ADVICE" => Ok(Self::DebitAdvice),
            _ => Err(AccountingError::InvalidAmount),
        }
    }
}

/// Payment settlement channel for a cash or bank voucher.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PaymentMethod {
    /// Physical cash on hand (`111*`).
    Cash,
    /// Bank transfer / non-cash bank settlement (`112*`).
    Bank,
}

impl PaymentMethod {
    /// Returns the canonical persisted representation (`CASH` or `BANK`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cash => "CASH",
            Self::Bank => "BANK",
        }
    }
}

impl fmt::Display for PaymentMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for PaymentMethod {
    type Err = AccountingError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "CASH" => Ok(Self::Cash),
            "BANK" => Ok(Self::Bank),
            _ => Err(AccountingError::InvalidAmount),
        }
    }
}

/// Rounds a non-negative monetary amount half-up to 0 decimal places (`VND` precision, `BR-NFR-020`).
///
/// # Errors
///
/// Returns [`AccountingError::NegativeAmount`] if `amount < 0`.
pub fn round_half_up_0(amount: Money) -> Result<Money, AccountingError> {
    if amount.is_negative() {
        return Err(AccountingError::NegativeAmount);
    }
    let rounded = amount
        .as_decimal()
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
    Ok(Money::from_decimal(rounded))
}

/// Validated cash or bank voucher amounts and account pair ready to emit 2 balanced GL lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CashVoucherLines {
    /// Cash/bank voucher kind (`PT`, `PC`, `BC`, `BN`).
    pub kind: CashVoucherKind,
    /// Cash or bank GL account code (e.g. `1111`, `1121`).
    pub cash_account_code: String,
    /// Counterpart GL account code (e.g. `131`, `331`, `141`, `5111`, `642`).
    pub counterpart_account_code: String,
    /// Three-letter uppercase ISO 4217 currency code (e.g. `VND`, `USD`).
    pub currency_code: String,
    /// Original transaction amount in `currency_code` (`> 0`).
    pub orig_amount: Money,
    /// Exchange rate to functional `VND` (`> 0`; must equal `1` when `currency_code == "VND"`).
    pub fx_rate: Money,
    /// Functional `VND` amount (`round_half_up_0(orig_amount * fx_rate) > 0`).
    pub amount_vnd: Money,
}

impl CashVoucherLines {
    /// Validates cash/bank voucher inputs and computes `amount_vnd` via half-up rounding.
    ///
    /// # Errors
    ///
    /// Returns [`AccountingError`] if account codes are blank or equal, currency/FX is invalid,
    /// amounts are non-positive, or arithmetic overflows.
    pub fn new(
        kind: CashVoucherKind,
        cash_account_code: impl Into<String>,
        counterpart_account_code: impl Into<String>,
        currency_code: impl Into<String>,
        orig_amount: Money,
        fx_rate: Money,
    ) -> Result<Self, AccountingError> {
        let cash_raw = cash_account_code.into();
        let counterpart_raw = counterpart_account_code.into();
        let cash_acct = cash_raw.trim();
        let counterpart_acct = counterpart_raw.trim();
        if cash_acct.is_empty() || counterpart_acct.is_empty() {
            return Err(AccountingError::EmptyAccount);
        }
        if cash_acct == counterpart_acct {
            return Err(AccountingError::InvalidAmount);
        }

        let currency = currency_code.into().trim().to_ascii_uppercase();
        if currency.len() != 3 || !currency.bytes().all(|b| b.is_ascii_uppercase()) {
            return Err(AccountingError::InvalidAmount);
        }

        if orig_amount.is_negative() || fx_rate.is_negative() {
            return Err(AccountingError::NegativeAmount);
        }
        if orig_amount.is_zero() || fx_rate.is_zero() {
            return Err(AccountingError::ZeroLine);
        }
        let one = Money::from_decimal(Decimal::ONE);
        if currency == "VND" && fx_rate != one {
            return Err(AccountingError::InvalidAmount);
        }

        let raw_vnd = orig_amount
            .as_decimal()
            .checked_mul(fx_rate.as_decimal())
            .ok_or(AccountingError::ArithmeticOverflow)?;
        let amount_vnd = round_half_up_0(Money::from_decimal(raw_vnd))?;
        if amount_vnd.is_zero() {
            return Err(AccountingError::Unbalanced);
        }

        Ok(Self {
            kind,
            cash_account_code: cash_acct.to_owned(),
            counterpart_account_code: counterpart_acct.to_owned(),
            currency_code: currency,
            orig_amount,
            fx_rate,
            amount_vnd,
        })
    }

    /// Translates this entry deterministically into 2 balanced GL [`VoucherLine`] items.
    ///
    /// - Inflows (`PT`/`BC`): `Dr cash_account_code`, `Cr counterpart_account_code`.
    /// - Outflows (`PC`/`BN`): `Dr counterpart_account_code`, `Cr cash_account_code`.
    ///
    /// # Errors
    ///
    /// Returns [`AccountingError`] if the resulting lines violate [`validate_voucher`].
    pub fn to_gl_lines(&self) -> Result<[VoucherLine; 2], AccountingError> {
        let lines = if self.kind.is_outflow() {
            [
                VoucherLine::new(&self.counterpart_account_code, self.amount_vnd, Money::ZERO),
                VoucherLine::new(&self.cash_account_code, Money::ZERO, self.amount_vnd),
            ]
        } else {
            [
                VoucherLine::new(&self.cash_account_code, self.amount_vnd, Money::ZERO),
                VoucherLine::new(&self.counterpart_account_code, Money::ZERO, self.amount_vnd),
            ]
        };
        validate_voucher(&lines)?;
        Ok(lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn money(raw: &str) -> Money {
        Money::parse_exact(raw).expect("valid test decimal")
    }

    #[test]
    fn cash_voucher_kind_codes_outflow_and_payment_method() {
        assert_eq!(CashVoucherKind::Receipt.voucher_type_code(), "PT");
        assert!(!CashVoucherKind::Receipt.is_outflow());
        assert_eq!(
            CashVoucherKind::Receipt.payment_method(),
            PaymentMethod::Cash
        );

        assert_eq!(CashVoucherKind::Payment.voucher_type_code(), "PC");
        assert!(CashVoucherKind::Payment.is_outflow());
        assert_eq!(
            CashVoucherKind::Payment.payment_method(),
            PaymentMethod::Cash
        );

        assert_eq!(CashVoucherKind::CreditAdvice.voucher_type_code(), "BC");
        assert!(!CashVoucherKind::CreditAdvice.is_outflow());
        assert_eq!(
            CashVoucherKind::CreditAdvice.payment_method(),
            PaymentMethod::Bank
        );

        assert_eq!(CashVoucherKind::DebitAdvice.voucher_type_code(), "BN");
        assert!(CashVoucherKind::DebitAdvice.is_outflow());
        assert_eq!(
            CashVoucherKind::DebitAdvice.payment_method(),
            PaymentMethod::Bank
        );
    }

    #[test]
    fn cash_voucher_lines_translate_inflow_and_outflow_with_fx_rounding() {
        let inflow = CashVoucherLines::new(
            CashVoucherKind::CreditAdvice,
            " 1121 ",
            " 131 ",
            " usd ",
            money("100.00"),
            money("25400.505"),
        )
        .expect("valid inflow");
        // 100 * 25400.505 = 2540050.5 -> half-up = 2540051
        assert_eq!(inflow.amount_vnd, money("2540051"));
        assert_eq!(inflow.currency_code, "USD");
        let inflow_gl = inflow.to_gl_lines().expect("balanced");
        assert_eq!(
            inflow_gl[0],
            VoucherLine::new("1121", money("2540051"), Money::ZERO)
        );
        assert_eq!(
            inflow_gl[1],
            VoucherLine::new("131", Money::ZERO, money("2540051"))
        );

        let outflow = CashVoucherLines::new(
            CashVoucherKind::Payment,
            "1111",
            "331",
            "VND",
            money("1500000"),
            money("1"),
        )
        .expect("valid outflow");
        let outflow_gl = outflow.to_gl_lines().expect("balanced");
        assert_eq!(
            outflow_gl[0],
            VoucherLine::new("331", money("1500000"), Money::ZERO)
        );
        assert_eq!(
            outflow_gl[1],
            VoucherLine::new("1111", Money::ZERO, money("1500000"))
        );
    }

    #[test]
    fn cash_voucher_lines_reject_invalid_inputs() {
        assert_eq!(
            CashVoucherLines::new(
                CashVoucherKind::Payment,
                " ",
                "331",
                "VND",
                money("100"),
                money("1")
            ),
            Err(AccountingError::EmptyAccount)
        );
        assert_eq!(
            CashVoucherLines::new(
                CashVoucherKind::Payment,
                "1111",
                "1111",
                "VND",
                money("100"),
                money("1")
            ),
            Err(AccountingError::InvalidAmount)
        );
        assert_eq!(
            CashVoucherLines::new(
                CashVoucherKind::Payment,
                "1111",
                "331",
                "VN",
                money("100"),
                money("1")
            ),
            Err(AccountingError::InvalidAmount)
        );
        assert_eq!(
            CashVoucherLines::new(
                CashVoucherKind::Payment,
                "1111",
                "331",
                "VND",
                money("100"),
                money("2")
            ),
            Err(AccountingError::InvalidAmount)
        );
        assert_eq!(
            CashVoucherLines::new(
                CashVoucherKind::Payment,
                "1111",
                "331",
                "VND",
                money("-100"),
                money("1")
            ),
            Err(AccountingError::NegativeAmount)
        );
        assert_eq!(
            CashVoucherLines::new(
                CashVoucherKind::Payment,
                "1111",
                "331",
                "VND",
                money("0"),
                money("1")
            ),
            Err(AccountingError::ZeroLine)
        );
    }
}
