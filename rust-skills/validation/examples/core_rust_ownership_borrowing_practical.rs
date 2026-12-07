pub struct LedgerBuffer {
    entries: Vec<i64>,
    sealed: bool,
}

impl LedgerBuffer {
    pub fn push_if_open(&mut self, val: i64) -> bool {
        if self.sealed {
            return false;
        }
        self.entries.push(val);
        true
    }

    pub fn sum(&self) -> i64 {
        self.entries.iter().sum()
    }
}
