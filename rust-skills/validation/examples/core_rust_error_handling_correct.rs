use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    EmptyInput,
    InvalidPort(ParseIntError),
    PortOutOfRange(u32),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "port configuration is empty"),
            Self::InvalidPort(err) => write!(f, "invalid port integer: {err}"),
            Self::PortOutOfRange(port) => write!(f, "port {port} out of valid range 1..=65535"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidPort(err) => Some(err),
            Self::EmptyInput | Self::PortOutOfRange(_) => None,
        }
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(err: ParseIntError) -> Self {
        Self::InvalidPort(err)
    }
}

pub fn parse_port(raw: &str) -> Result<u16, ConfigError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ConfigError::EmptyInput);
    }
    let parsed: u32 = trimmed.parse()?;
    u16::try_from(parsed)
        .ok()
        .filter(|&p| p > 0)
        .ok_or(ConfigError::PortOutOfRange(parsed))
}
