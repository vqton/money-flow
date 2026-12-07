#[derive(Debug, PartialEq, Eq)]
pub enum ParseRangeError {
    MissingSeparator,
    InvalidBound,
    InvertedBounds { start: u32, end: u32 },
}

pub fn parse_inclusive_range(raw: &str) -> Result<(u32, u32), ParseRangeError> {
    let (lhs, rhs) = raw
        .split_once("..")
        .ok_or(ParseRangeError::MissingSeparator)?;
    let start: u32 = lhs.trim().parse().map_err(|_| ParseRangeError::InvalidBound)?;
    let end: u32 = rhs.trim().parse().map_err(|_| ParseRangeError::InvalidBound)?;
    if start > end {
        return Err(ParseRangeError::InvertedBounds { start, end });
    }
    Ok((start, end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_range() -> Result<(), Box<dyn std::error::Error>> {
        let bounds = parse_inclusive_range("10..20").map_err(|e| format!("{e:?}"))?;
        assert_eq!(bounds, (10, 20));
        Ok(())
    }

    #[test]
    fn rejects_inverted_bounds() {
        assert_eq!(
            parse_inclusive_range("20..10"),
            Err(ParseRangeError::InvertedBounds { start: 20, end: 10 })
        );
    }
}
