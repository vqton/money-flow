use std::sync::atomic::{AtomicBool, Ordering};

/// Safe replacement for `static mut`: zero `unsafe`, thread-safe by construction.
static FEATURE_ENABLED: AtomicBool = AtomicBool::new(false);

pub fn set_feature_enabled(enabled: bool) {
    FEATURE_ENABLED.store(enabled, Ordering::Release);
}

pub fn is_feature_enabled() -> bool {
    FEATURE_ENABLED.load(Ordering::Acquire)
}
