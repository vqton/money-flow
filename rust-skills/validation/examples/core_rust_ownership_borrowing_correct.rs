pub fn total_len(items: &[String]) -> usize {
    items.iter().map(String::len).sum()
}
