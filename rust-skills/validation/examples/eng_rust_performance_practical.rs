/// Sums top `k` positive values using a single pass without cloning the input slice.
pub fn sum_positive_above(values: &[i64], threshold: i64) -> i64 {
    values
        .iter()
        .copied()
        .filter(|&v| v > threshold)
        .fold(0i64, i64::saturating_add)
}
