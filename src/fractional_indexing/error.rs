/// Errors from the base (unjittered) fractional indexing logic.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// The key is not a well-formed order key.
    InvalidOrderKey(String),
    /// The lower bound is not strictly below the upper bound.
    BoundsNotInOrder(String),
    /// There is no room left to make a key beyond this bound.
    KeySpaceExhausted(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidOrderKey(details) => write!(formatter, "invalid order key: {details}"),
            Error::BoundsNotInOrder(details) => {
                write!(
                    formatter,
                    "lower bound must be below upper bound: {details}"
                )
            }
            Error::KeySpaceExhausted(details) => write!(formatter, "{details}"),
        }
    }
}

impl std::error::Error for Error {}
