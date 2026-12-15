//! Regime-aware Chart of Accounts and Tax Rate templates (`TT99` & `TT133`).

/// Seed row for a Chart of Accounts entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountSeed {
    /// Account code (e.g., `"1111"`, `"131"`).
    pub code: &'static str,
    /// Statutory account name.
    pub name: &'static str,
    /// Account classification (`ASSET`, `LIABILITY`, `EQUITY`, `REVENUE`, `EXPENSE`).
    pub account_type: &'static str,
    /// Theo dõi chi tiết theo Đối tượng (Khách hàng / Nhà cung cấp).
    pub track_partner: bool,
    /// Theo dõi chi tiết theo Tài khoản ngân hàng.
    pub track_bank: bool,
    /// Theo dõi chi tiết theo Vật tư / Hàng hóa.
    pub track_item: bool,
}

const fn acc(
    code: &'static str,
    name: &'static str,
    account_type: &'static str,
    track_partner: bool,
    track_bank: bool,
    track_item: bool,
) -> AccountSeed {
    AccountSeed {
        code,
        name,
        account_type,
        track_partner,
        track_bank,
        track_item,
    }
}

/// Seed row for a statutory tax rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaxRateSeed {
    /// Tax code (e.g., `"VAT10"`).
    pub code: &'static str,
    /// Decimal rate string (e.g., `"0.10"`).
    pub rate: &'static str,
}

const TT99_COA: &[AccountSeed] = &[
    acc("111", "Tiền mặt", "ASSET", false, false, false),
    acc("1111", "Tiền Việt Nam", "ASSET", false, false, false),
    acc("112", "Tiền gửi ngân hàng", "ASSET", false, true, false),
    acc("1121", "Tiền Việt Nam", "ASSET", false, true, false),
    acc(
        "131",
        "Phải thu của khách hàng",
        "ASSET",
        true,
        false,
        false,
    ),
    acc("156", "Hàng hóa", "ASSET", false, false, true),
    acc(
        "331",
        "Phải trả cho người bán",
        "LIABILITY",
        true,
        false,
        false,
    ),
    acc(
        "3331",
        "Thuế GTGT phải nộp",
        "LIABILITY",
        false,
        false,
        false,
    ),
    acc(
        "411",
        "Vốn đầu tư của chủ sở hữu",
        "EQUITY",
        false,
        false,
        false,
    ),
    acc(
        "421",
        "Lợi nhuận sau thuế chưa phân phối",
        "EQUITY",
        false,
        false,
        false,
    ),
    acc(
        "511",
        "Doanh thu bán hàng và cung cấp dịch vụ",
        "REVENUE",
        false,
        false,
        false,
    ),
    acc(
        "621",
        "Chi phí nguyên liệu, vật liệu trực tiếp",
        "EXPENSE",
        false,
        false,
        false,
    ),
    acc(
        "622",
        "Chi phí nhân công trực tiếp",
        "EXPENSE",
        false,
        false,
        false,
    ),
    acc(
        "627",
        "Chi phí sản xuất chung",
        "EXPENSE",
        false,
        false,
        false,
    ),
    acc("632", "Giá vốn hàng bán", "EXPENSE", false, false, false),
    acc("641", "Chi phí bán hàng", "EXPENSE", false, false, false),
    acc(
        "642",
        "Chi phí quản lý doanh nghiệp",
        "EXPENSE",
        false,
        false,
        false,
    ),
    acc("821", "Chi phí thuế TNDN", "EXPENSE", false, false, false),
    acc(
        "911",
        "Xác định kết quả kinh doanh",
        "EQUITY",
        false,
        false,
        false,
    ),
];

const TT133_COA: &[AccountSeed] = &[
    acc("111", "Tiền mặt", "ASSET", false, false, false),
    acc("112", "Tiền gửi ngân hàng", "ASSET", false, true, false),
    acc(
        "131",
        "Phải thu của khách hàng",
        "ASSET",
        true,
        false,
        false,
    ),
    acc(
        "154",
        "Chi phí sản xuất, kinh doanh dở dang",
        "ASSET",
        false,
        false,
        true,
    ),
    acc("156", "Hàng hóa", "ASSET", false, false, true),
    acc(
        "331",
        "Phải trả cho người bán",
        "LIABILITY",
        true,
        false,
        false,
    ),
    acc(
        "3331",
        "Thuế GTGT phải nộp",
        "LIABILITY",
        false,
        false,
        false,
    ),
    acc(
        "411",
        "Vốn đầu tư của chủ sở hữu",
        "EQUITY",
        false,
        false,
        false,
    ),
    acc(
        "421",
        "Lợi nhuận sau thuế chưa phân phối",
        "EQUITY",
        false,
        false,
        false,
    ),
    acc(
        "511",
        "Doanh thu bán hàng và cung cấp dịch vụ",
        "REVENUE",
        false,
        false,
        false,
    ),
    acc("632", "Giá vốn hàng bán", "EXPENSE", false, false, false),
    acc("6421", "Chi phí bán hàng", "EXPENSE", false, false, false),
    acc(
        "6422",
        "Chi phí quản lý doanh nghiệp",
        "EXPENSE",
        false,
        false,
        false,
    ),
    acc("821", "Chi phí thuế TNDN", "EXPENSE", false, false, false),
    acc(
        "911",
        "Xác định kết quả kinh doanh",
        "EQUITY",
        false,
        false,
        false,
    ),
];

const TAX_RATES: &[TaxRateSeed] = &[
    TaxRateSeed {
        code: "VAT0",
        rate: "0.00",
    },
    TaxRateSeed {
        code: "VAT5",
        rate: "0.05",
    },
    TaxRateSeed {
        code: "VAT8",
        rate: "0.08",
    },
    TaxRateSeed {
        code: "VAT10",
        rate: "0.10",
    },
    TaxRateSeed {
        code: "KCT",
        rate: "0.00",
    },
];

/// Returns the Chart of Accounts template for the given accounting regime (`"TT99"` or `"TT133"`).
#[must_use]
pub fn coa_template(regime: &str) -> &'static [AccountSeed] {
    match regime {
        "TT133" => TT133_COA,
        _ => TT99_COA,
    }
}

/// Returns the standard Vietnamese statutory tax rate seeds.
#[must_use]
pub fn tax_rates_template() -> &'static [TaxRateSeed] {
    TAX_RATES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coa_templates_enforce_detail_tracking_flags() {
        let tt99 = coa_template("TT99");
        let a131 = tt99.iter().find(|a| a.code == "131").expect("131");
        assert!(a131.track_partner && !a131.track_bank && !a131.track_item);

        let a1121 = tt99.iter().find(|a| a.code == "1121").expect("1121");
        assert!(a1121.track_bank && !a1121.track_partner);

        let a156 = tt99.iter().find(|a| a.code == "156").expect("156");
        assert!(a156.track_item);
    }
}
