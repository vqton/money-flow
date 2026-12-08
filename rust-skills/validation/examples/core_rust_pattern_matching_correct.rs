pub enum PeriodStatus {
    Open,
    Closed,
}

pub fn can_post(status: PeriodStatus) -> bool {
    match status {
        PeriodStatus::Open => true,
        PeriodStatus::Closed => false,
    }
}
