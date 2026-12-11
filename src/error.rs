use crate::fractional_indexing;

/// Errors returned by this crate.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// A bound is not a valid order key, the bounds are not in ascending
    /// order, or there is no room left for a key on that side.
    InvalidKey(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidKey(details) => write!(formatter, "invalid key: {details}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<fractional_indexing::Error> for Error {
    fn from(base_error: fractional_indexing::Error) -> Self {
        Error::InvalidKey(base_error.to_string())
    }
}
