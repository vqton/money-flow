pub mod domain {
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Ticket {
        pub id: u64,
        pub created_at_epoch_s: i64,
        pub title: String,
    }

    #[derive(Debug, PartialEq, Eq)]
    pub enum TicketError {
        EmptyTitle,
    }

    pub fn create_ticket(id: u64, now_epoch_s: i64, title: &str) -> Result<Ticket, TicketError> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(TicketError::EmptyTitle);
        }
        Ok(Ticket {
            id,
            created_at_epoch_s: now_epoch_s,
            title: trimmed.to_string(),
        })
    }
}

pub mod app {
    use super::domain::{Ticket, TicketError, create_ticket};

    pub trait Clock {
        fn now_epoch_s(&self) -> i64;
    }

    pub trait TicketSink {
        fn save(&self, ticket: &Ticket);
    }

    pub fn open_ticket(
        clock: &dyn Clock,
        sink: &dyn TicketSink,
        id: u64,
        title: &str,
    ) -> Result<Ticket, TicketError> {
        let ticket = create_ticket(id, clock.now_epoch_s(), title)?;
        sink.save(&ticket);
        Ok(ticket)
    }
}
