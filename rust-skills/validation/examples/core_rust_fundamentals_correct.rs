#[must_use]
pub fn classify_amount(amount: i64) -> &'static str {
    if amount <= 0 {
        return "non-positive";
    }
    if amount >= 5_000_000 {
        "non-cash-required"
    } else {
        "standard"
    }
}
