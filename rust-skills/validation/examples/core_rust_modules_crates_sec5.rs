// Example of a clean module boundary with `pub(crate)` internals and a `pub` facade.
mod engine {
    /// Internal state hidden from external crate consumers.
    pub(crate) struct InternalConfig {
        pub(crate) max_retries: u8,
    }

    impl InternalConfig {
        pub(crate) fn default_config() -> Self {
            Self { max_retries: 3 }
        }
    }
}

pub mod client {
    use super::engine::InternalConfig;

    /// Public API type; internal `InternalConfig` is not leaked in the signature.
    pub struct Client {
        retries: u8,
    }

    impl Client {
        pub fn new() -> Self {
            let cfg = InternalConfig::default_config();
            Self {
                retries: cfg.max_retries,
            }
        }

        pub fn max_retries(&self) -> u8 {
            self.retries
        }
    }

    impl Default for Client {
        fn default() -> Self {
            Self::new()
        }
    }
}

pub use client::Client;
