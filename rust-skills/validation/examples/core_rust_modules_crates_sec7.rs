pub mod validation {
    #[derive(Debug, PartialEq, Eq)]
    pub struct ValidatedName(String);

    impl ValidatedName {
        pub fn parse(raw: &str) -> Option<Self> {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(Self(trimmed.to_string()))
            }
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }
    }
}

pub use validation::ValidatedName;

pub fn greet(name: &ValidatedName) -> String {
    format!("hello, {}", name.as_str())
}
