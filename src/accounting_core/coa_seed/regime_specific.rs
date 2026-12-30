//! Regime-specific statutory COA entries (`TT99_2025` vs `TT133_2016`).

use super::RawSeedRow;

#[rustfmt::skip]
pub(super) const TT99_ONLY_ACCOUNTS: &[RawSeedRow] = &[
    ("158", "Hàng hóa kho bảo thuế", "Goods in bonded warehouse", "DEBIT", None, 1, false, false),
    ("212", "Tài sản cố định thuê tài chính", "Finance lease fixed assets", "DEBIT", None, 1, false, false),
    ("213", "Tài sản cố định vô hình", "Intangible fixed assets", "DEBIT", None, 1, false, false),
    ("217", "Bất động sản đầu tư", "Investment properties", "DEBIT", None, 1, false, false),
    ("221", "Đầu tư vào công ty con", "Investments in subsidiaries", "DEBIT", None, 1, false, false),
    ("222", "Đầu tư vào công ty liên doanh, liên kết", "Investments in associates and joint ventures", "DEBIT", None, 1, false, false),
    ("243", "Tài sản thuế thu nhập hoãn lại", "Deferred tax assets", "DEBIT", None, 1, false, false),
    ("347", "Thuế thu nhập hoãn lại phải trả", "Deferred tax liabilities", "CREDIT", None, 1, false, false),
    ("521", "Các khoản giảm trừ doanh thu", "Revenue deductions", "DEBIT", None, 1, false, false),
    ("5211", "Chiết khấu thương mại", "Trade discounts", "DEBIT", Some("521"), 2, false, false),
    ("5212", "Hàng bán bị trả lại", "Sales returns", "DEBIT", Some("521"), 2, false, false),
    ("5213", "Giảm giá hàng bán", "Sales allowances", "DEBIT", Some("521"), 2, false, false),
    ("621", "Chi phí nguyên liệu, vật liệu trực tiếp", "Direct raw material costs", "DEBIT", None, 1, false, false),
    ("622", "Chi phí nhân công trực tiếp", "Direct labor costs", "DEBIT", None, 1, false, false),
    ("623", "Chi phí sử dụng máy thi công", "Construction machinery costs", "DEBIT", None, 1, false, false),
    ("627", "Chi phí sản xuất chung", "Manufacturing overhead", "DEBIT", None, 1, false, false),
    ("641", "Chi phí bán hàng", "Selling expenses", "DEBIT", None, 1, false, false),
    ("8212", "Chi phí thuế TNDN hoãn lại", "Deferred CIT expense", "DEBIT", Some("821"), 2, false, false),
];

#[rustfmt::skip]
pub(super) const TT133_ONLY_ACCOUNTS: &[RawSeedRow] = &[
    ("6421", "Chi phí bán hàng", "Selling expenses", "DEBIT", Some("642"), 2, false, false),
    ("6422", "Chi phí quản lý kinh doanh", "Administrative expenses", "DEBIT", Some("642"), 2, false, false),
];
