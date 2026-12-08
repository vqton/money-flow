// Pure Rust demonstration of feature-gated or workspace-friendly dependency-free config parsing.
// Corresponding Cargo.toml pattern:
// [workspace]
// resolver = "3"
// members = ["crates/*"]
// [workspace.package]
// edition = "2024"
// [workspace.dependencies]
// thiserror = "2"

/// Zero-dependency manifest metadata model used by build/tooling checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateSpec {
    pub name: String,
    pub edition: u16,
    pub features: Vec<String>,
}

impl CrateSpec {
    pub fn is_edition_2024(&self) -> bool {
        self.edition == 2024
    }

    pub fn has_feature(&self, flag: &str) -> bool {
        self.features.iter().any(|f| f == flag)
    }
}
