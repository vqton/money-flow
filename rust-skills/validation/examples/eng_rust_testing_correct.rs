pub fn divide_checked(numerator: i64, denominator: i64) -> Option<i64> {
    if denominator == 0 {
        None
    } else {
        numerator.checked_div(denominator)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divides_evenly() {
        assert_eq!(divide_checked(42, 6), Some(7));
    }

    #[test]
    fn returns_none_on_zero_denominator() {
        assert_eq!(divide_checked(10, 0), None);
    }

    #[test]
    fn returns_none_on_signed_overflow() {
        assert_eq!(divide_checked(i64::MIN, -1), None);
    }
}
