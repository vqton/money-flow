use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainError {
    ZeroQuantity,
    AlreadyFinalized,
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroQuantity => f.write_str("quantity must be greater than zero"),
            Self::AlreadyFinalized => f.write_str("order is already finalized"),
        }
    }
}

impl std::error::Error for DomainError {}

/// Value object: guaranteed non-zero at construction time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PositiveQty(u64);

impl PositiveQty {
    pub fn new(raw: u64) -> Result<Self, DomainError> {
        if raw == 0 {
            return Err(DomainError::ZeroQuantity);
        }
        Ok(Self(raw))
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

/// Aggregate state machine: illegal combinations cannot exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderState {
    Draft { qty: PositiveQty },
    Confirmed { qty: PositiveQty, confirmed_at: i64 },
}

impl OrderState {
    pub fn confirm(self, now_epoch_s: i64) -> Result<Self, DomainError> {
        match self {
            Self::Draft { qty } => Ok(Self::Confirmed {
                qty,
                confirmed_at: now_epoch_s,
            }),
            Self::Confirmed { .. } => Err(DomainError::AlreadyFinalized),
        }
    }
}
