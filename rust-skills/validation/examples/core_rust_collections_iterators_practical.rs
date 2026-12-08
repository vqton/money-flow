use std::collections::HashMap;

pub fn group_by_key<T, K, F>(items: Vec<T>, mut key_fn: F) -> HashMap<K, Vec<T>>
where
    K: Eq + std::hash::Hash,
    F: FnMut(&T) -> K,
{
    let mut grouped: HashMap<K, Vec<T>> = HashMap::with_capacity(items.len());
    for item in items {
        let key = key_fn(&item);
        grouped.entry(key).or_default().push(item);
    }
    grouped
}

pub fn top_n_labels(counts: &[(String, usize)], limit: usize) -> Vec<&str> {
    let mut refs: Vec<(&str, usize)> = counts.iter().map(|(s, c)| (s.as_str(), *c)).collect();
    refs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    refs.into_iter().take(limit).map(|(s, _)| s).collect()
}
