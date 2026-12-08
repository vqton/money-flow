#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoucherState {
    Draft,
    Posted { official_no: String },
    Voided { reason: String },
}
