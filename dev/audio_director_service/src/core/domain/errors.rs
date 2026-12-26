use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    NotFound(String),
    Invalid(String),
    Persistence(String),
}

impl fmt::Display for DomainError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(message) => write!(formatter, "Not found: {message}"),
            Self::Invalid(message) => write!(formatter, "Invalid data: {message}"),
            Self::Persistence(message) => write!(formatter, "Persistence error: {message}"),
        }
    }
}

impl std::error::Error for DomainError {}
