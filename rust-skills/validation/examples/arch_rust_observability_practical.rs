use std::cell::RefCell;

#[derive(Default)]
pub struct MemoryEventSink {
    pub events: RefCell<Vec<String>>,
}

impl MemoryEventSink {
    pub fn push_field(&self, key: &str, val: &str) {
        self.events.borrow_mut().push(format!("{key}={val}"));
    }
}
