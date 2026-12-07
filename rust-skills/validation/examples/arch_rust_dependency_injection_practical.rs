use std::sync::Mutex;

pub trait AuditSink {
    fn record(&self, event: &str);
}

#[derive(Default)]
pub struct FakeAuditSink {
    events: Mutex<Vec<String>>,
}

impl FakeAuditSink {
    pub fn events(&self) -> Vec<String> {
        self.events.lock().map(|g| g.clone()).unwrap_or_default()
    }
}

impl AuditSink for FakeAuditSink {
    fn record(&self, event: &str) {
        if let Ok(mut guard) = self.events.lock() {
            guard.push(event.to_string());
        }
    }
}

pub fn execute_action(audit: &dyn AuditSink, name: &str) {
    audit.record(name);
}
