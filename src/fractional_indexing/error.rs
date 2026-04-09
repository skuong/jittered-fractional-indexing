#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidOrderKey(String),
    A(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidOrderKey(s) => write!(f, "invalid order key: {}", s),
            Error::A(s) => write!(f, "{}", s),
        }
    }
}

impl std::error::Error for Error {}
