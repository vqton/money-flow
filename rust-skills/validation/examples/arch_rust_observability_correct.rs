use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
}

/// Pure-`std` structured log record modeling the pattern used by `tracing` events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuredEvent {
    pub level: LogLevel,
    pub target: &'static str,
    pub message: &'static str,
    pub fields: Vec<(&'static str, String)>,
}

pub trait EventSink {
    fn emit(&self, event: StructuredEvent);
}

pub fn record_request_outcome(
    sink: &dyn EventSink,
    request_id: &str,
    status: u16,
) {
    let level = if status >= 500 {
        LogLevel::Error
    } else if status >= 400 {
        LogLevel::Warn
    } else {
        LogLevel::Info
    };
    sink.emit(StructuredEvent {
        level,
        target: "api::request",
        message: "request completed",
        fields: vec![
            ("request_id", request_id.to_string()),
            ("status", status.to_string()),
        ],
    });
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN",
            Self::Info => "INFO",
            Self::Debug => "DEBUG",
        };
        f.write_str(s)
    }
}
