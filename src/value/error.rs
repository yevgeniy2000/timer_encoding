use core::fmt;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ValueError {
    InvalidBufferLength,
    DecodingError,
    ValidationErr(&'static str),
}

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValueError::InvalidBufferLength => write!(f, "Invalid buffer length"),
            ValueError::DecodingError => write!(f, "Decoding error"),
            ValueError::ValidationErr(msg) => write!(f, "Validation error: {}", msg),
        }
    }
}
