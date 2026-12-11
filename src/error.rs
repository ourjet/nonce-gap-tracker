use std::fmt;

/// Everything that can go wrong while reading a log or scanning nonces.
#[derive(Debug, PartialEq, Eq)]
pub enum NonceError {
    MissingField(String),
    NotAString(String),
    BadNumber(String),
    EmptyAddress,
    UnknownAddress(String),
    Usage(String),
    Line(usize, Box<NonceError>),
}

impl fmt::Display for NonceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NonceError::MissingField(key) => write!(f, "missing field `{}`", key),
            NonceError::NotAString(key) => write!(f, "field `{}` is not a quoted string", key),
            NonceError::BadNumber(key) => write!(f, "field `{}` is not a non-negative integer", key),
            NonceError::EmptyAddress => write!(f, "address is empty"),
            NonceError::UnknownAddress(address) => write!(f, "no records for address `{}`", address),
            NonceError::Usage(message) => write!(f, "{}", message),
            NonceError::Line(number, inner) => write!(f, "line {}: {}", number, inner),
        }
    }
}

impl std::error::Error for NonceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            NonceError::Line(_, inner) => Some(inner.as_ref()),
            _ => None,
        }
    }
}
