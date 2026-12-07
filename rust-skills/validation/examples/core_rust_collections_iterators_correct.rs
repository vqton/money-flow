use std::collections::BTreeMap;

/// Deterministic word-frequency counter using `BTreeMap::entry`.
pub fn count_words<'a>(words: impl IntoIterator<Item = &'a str>) -> BTreeMap<&'a str, usize> {
    let mut counts = BTreeMap::new();
    for word in words {
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// Zero-intermediate-allocation pipeline filtering and summing even squares.
pub fn sum_even_squares(values: &[i64]) -> i64 {
    values
        .iter()
        .copied()
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .sum()
}

/// Generic helper taking the least restrictive closure bound (`FnMut`).
pub fn apply_while<T, F>(items: &[T], mut predicate: F) -> Vec<&T>
where
    F: FnMut(&T) -> bool,
{
    items.iter().take_while(|item| predicate(item)).collect()
}
