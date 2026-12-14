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
    AccountSeed {
        code: "111",
        name: "Tiền mặt",
        account_type: "ASSET",
    },
    AccountSeed {
        code: "1111",
        name: "Tiền Việt Nam",
        account_type: "ASSET",
    },
    AccountSeed {
        code: "112",
        name: "Tiền gửi ngân hàng",
        account_type: "ASSET",
    },
    AccountSeed {
        code: "1121",
        name: "Tiền Việt Nam",
        account_type: "ASSET",
    },
    AccountSeed {
        code: "131",
        name: "Phải thu của khách hàng",
        account_type: "ASSET",
    },
    AccountSeed {
        code: "156",
        name: "Hàng hóa",
        account_type: "ASSET",
    },
    AccountSeed {
        code: "331",
        name: "Phải trả cho người bán",
        account_type: "LIABILITY",
    },
    AccountSeed {
        code: "3331",
        name: "Thuế GTGT phải nộp",
        account_type: "LIABILITY",
    },
    AccountSeed {
        code: "411",
        name: "Vốn đầu tư của chủ sở hữu",
        account_type: "EQUITY",
    },
    AccountSeed {
        code: "421",
        name: "Lợi nhuận sau thuế chưa phân phối",
        account_type: "EQUITY",
    },
    AccountSeed {
        code: "511",
        name: "Doanh thu bán hàng và cung cấp dịch vụ",
        account_type: "REVENUE",
    },
    AccountSeed {
        code: "621",
        name: "Chi phí nguyên liệu, vật liệu trực tiếp",
        account_type: "EXPENSE",
    },
    AccountSeed {
        code: "622",
        name: "Chi phí nhân công trực tiếp",
        account_type: "EXPENSE",
    },
    AccountSeed {
        code: "627",
        name: "Chi phí sản xuất chung",
        account_type: "EXPENSE",
    },
    AccountSeed {
        code: "632",
        name: "Giá vốn hàng bán",
        account_type: "EXPENSE",
    },
    AccountSeed {
        code: "641",
        name: "Chi phí bán hàng",
        account_type: "EXPENSE",
    },
    AccountSeed {
        code: "642",
        name: "Chi phí quản lý doanh nghiệp",
        account_type: "EXPENSE",
    },
    AccountSeed {
        code: "821",
        name: "Chi phí thuế TNDN",
        account_type: "EXPENSE",
    },
    AccountSeed {
        code: "911",
        name: "Xác định kết quả kinh doanh",
        account_type: "EQUITY",
    },
];

const TT133_COA: &[AccountSeed] = &[
    AccountSeed {
        code: "111",
        name: "Tiền mặt",
        account_type: "ASSET",
    },
    AccountSeed {
        code: "112",
        name: "Tiền gửi ngân hàng",
        account_type: "ASSET",
    },
    AccountSeed {
        code: "131",
        name: "Phải thu của khách hàng",
        account_type: "ASSET",
    },
    AccountSeed {
        code: "154",
        name: "Chi phí sản xuất, kinh doanh dở dang",
        account_type: "ASSET",
    },
    AccountSeed {
        code: "156",
        name: "Hàng hóa",
        account_type: "ASSET",
    },
    AccountSeed {
        code: "331",
        name: "Phải trả cho người bán",
        account_type: "LIABILITY",
    },
    AccountSeed {
        code: "3331",
        name: "Thuế GTGT phải nộp",
        account_type: "LIABILITY",
    },
    AccountSeed {
        code: "411",
        name: "Vốn đầu tư của chủ sở hữu",
        account_type: "EQUITY",
    },
    AccountSeed {
        code: "421",
        name: "Lợi nhuận sau thuế chưa phân phối",
        account_type: "EQUITY",
    },
    AccountSeed {
        code: "511",
        name: "Doanh thu bán hàng và cung cấp dịch vụ",
        account_type: "REVENUE",
    },
    AccountSeed {
        code: "632",
        name: "Giá vốn hàng bán",
        account_type: "EXPENSE",
    },
    AccountSeed {
        code: "6421",
        name: "Chi phí bán hàng",
        account_type: "EXPENSE",
    },
    AccountSeed {
        code: "6422",
        name: "Chi phí quản lý doanh nghiệp",
        account_type: "EXPENSE",
    },
    AccountSeed {
        code: "821",
        name: "Chi phí thuế TNDN",
        account_type: "EXPENSE",
    },
    AccountSeed {
        code: "911",
        name: "Xác định kết quả kinh doanh",
        account_type: "EQUITY",
    },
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
