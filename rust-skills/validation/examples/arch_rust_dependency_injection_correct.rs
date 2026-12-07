use std::sync::Arc;

pub trait Notifier: Send + Sync {
    fn notify(&self, target: &str, message: &str);
}

/// Static-dispatch constructor injection (zero vtable overhead).
pub struct AlertService<N> {
    notifier: N,
}

impl<N: Notifier> AlertService<N> {
    pub fn new(notifier: N) -> Self {
        Self { notifier }
    }

    pub fn send_alert(&self, target: &str) {
        self.notifier.notify(target, "threshold exceeded");
    }
}

/// Dynamic-dispatch state container for multi-handler server wiring.
#[derive(Clone)]
pub struct AppServices {
    pub notifier: Arc<dyn Notifier>,
}

impl AppServices {
    pub fn new(notifier: Arc<dyn Notifier>) -> Self {
        Self { notifier }
    }
}
