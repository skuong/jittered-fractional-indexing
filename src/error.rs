use crate::fractional_indexing;

/// Errors returned by this crate.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidKey(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidKey(s) => write!(f, "invalid key: {}", s),
        }
    }
}

impl std::error::Error for Error {}

impl From<fractional_indexing::Error> for Error {
    fn from(e: fractional_indexing::Error) -> Self {
        Error::InvalidKey(e.to_string())
    }
}
