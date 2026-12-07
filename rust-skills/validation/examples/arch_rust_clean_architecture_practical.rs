use std::cell::RefCell;

pub struct FixedClock(pub i64);

pub struct MemorySink {
    pub saved: RefCell<Vec<String>>,
}

impl MemorySink {
    pub fn record(&self, item: &str) {
        self.saved.borrow_mut().push(item.to_string());
    }
}
