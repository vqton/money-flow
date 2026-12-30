//! Common Class 1 & Class 2 (Asset) statutory COA entries shared by `TT99_2025` and `TT133_2016`.

use super::RawSeedRow;

#[rustfmt::skip]
pub(super) const COMMON_ASSET_ACCOUNTS: &[RawSeedRow] = &[
    // Class 1: Current Assets
    ("111", "Tiền mặt", "Cash on hand", "DEBIT", None, 1, false, false),
    ("1111", "Tiền Việt Nam", "Cash in VND", "DEBIT", Some("111"), 2, false, false),
    ("1112", "Ngoại tệ (Tiền mặt)", "Cash in foreign currency", "DEBIT", Some("111"), 2, false, true),
    ("112", "Tiền gửi ngân hàng", "Cash in bank", "DEBIT", None, 1, false, false),
    ("1121", "Tiền gửi ngân hàng không kỳ hạn (VND)", "Demand deposits (VND)", "DEBIT", Some("112"), 2, false, false),
    ("1122", "Tiền gửi ngân hàng không kỳ hạn (Ngoại tệ)", "Demand deposits (Foreign currency)", "DEBIT", Some("112"), 2, false, true),
    ("113", "Tiền đang chuyển", "Cash in transit", "DEBIT", None, 1, false, false),
    ("121", "Chứng khoán kinh doanh", "Trading securities", "DEBIT", None, 1, false, false),
    ("128", "Đầu tư nắm giữ đến ngày đáo hạn", "Held-to-maturity investments", "DEBIT", None, 1, false, false),
    ("1281", "Tiền gửi có kỳ hạn", "Term deposits", "DEBIT", Some("128"), 2, false, false),
    ("1288", "Các khoản đầu tư khác nắm giữ đến ngày đáo hạn", "Other held-to-maturity investments", "DEBIT", Some("128"), 2, false, false),
    ("131", "Phải thu của khách hàng", "Trade receivables", "BOTH", None, 1, true, false),
    ("133", "Thuế GTGT được khấu trừ", "Deductible VAT", "DEBIT", None, 1, false, false),
    ("1331", "Thuế GTGT được khấu trừ của hàng hóa, dịch vụ", "Deductible VAT on goods and services", "DEBIT", Some("133"), 2, false, false),
    ("1332", "Thuế GTGT được khấu trừ của TSCĐ", "Deductible VAT on fixed assets", "DEBIT", Some("133"), 2, false, false),
    ("136", "Phải thu nội bộ", "Intra-company receivables", "BOTH", None, 1, true, false),
    ("1361", "Vốn kinh doanh ở đơn vị trực thuộc", "Operating capital in dependent units", "DEBIT", Some("136"), 2, true, false),
    ("1368", "Phải thu nội bộ khác", "Other intra-company receivables", "BOTH", Some("136"), 2, true, false),
    ("138", "Phải thu khác", "Other receivables", "BOTH", None, 1, false, false),
    ("1381", "Tài sản thiếu chờ xử lý", "Shortage of assets awaiting resolution", "DEBIT", Some("138"), 2, false, false),
    ("1388", "Phải thu khác", "Other receivables", "BOTH", Some("138"), 2, false, false),
    ("141", "Tạm ứng", "Advances to employees", "DEBIT", None, 1, false, false),
    ("151", "Hàng mua đang đi trên đường", "Goods in transit", "DEBIT", None, 1, false, false),
    ("152", "Nguyên liệu, vật liệu", "Raw materials", "DEBIT", None, 1, false, false),
    ("153", "Công cụ, dụng cụ", "Tools and supplies", "DEBIT", None, 1, false, false),
    ("154", "Chi phí sản xuất, kinh doanh dở dang", "Work in progress", "DEBIT", None, 1, false, false),
    ("155", "Thành phẩm", "Finished goods", "DEBIT", None, 1, false, false),
    ("156", "Hàng hóa", "Merchandise inventory", "DEBIT", None, 1, false, false),
    ("157", "Hàng gửi đi bán", "Goods on consignment", "DEBIT", None, 1, false, false),
    // Class 2: Non-Current Assets
    ("211", "Tài sản cố định hữu hình", "Tangible fixed assets", "DEBIT", None, 1, false, false),
    ("214", "Hao mòn tài sản cố định", "Accumulated depreciation", "CREDIT", None, 1, false, false),
    ("228", "Đầu tư góp vốn vào đơn vị khác", "Other long-term equity investments", "DEBIT", None, 1, false, false),
    ("229", "Dự phòng tổn thất tài sản", "Provision for asset impairment", "CREDIT", None, 1, false, false),
    ("241", "Xây dựng cơ bản dở dang", "Construction in progress", "DEBIT", None, 1, false, false),
    ("242", "Chi phí trả trước", "Prepaid expenses", "DEBIT", None, 1, false, false),
];
