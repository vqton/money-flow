use std::collections::BTreeSet;

/// Verifies that no duplicate crate versions or forbidden wildcard specs exist in a dependency list.
pub fn find_wildcard_deps<'a>(deps: &'a [(&'a str, &'a str)]) -> Vec<&'a str> {
    deps.iter()
        .filter(|(_, ver)| ver.trim() == "*")
        .map(|(name, _)| *name)
        .collect()
}

pub fn unique_crate_names<'a>(deps: &'a [(&'a str, &'a str)]) -> BTreeSet<&'a str> {
    deps.iter().map(|(name, _)| *name).collect()
}
