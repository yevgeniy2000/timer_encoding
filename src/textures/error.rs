use core::fmt;
use crate::value::ValueError;

/// Error types for texture-related operations.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TexturesError {
    /// The provided buffer is invalid or contains malformed data.
    InvalidBuffer,
    /// An invalid discriminant was encountered during decoding.
    InvalidDiscriminant,
    /// A texture reference points to an invalid or future texture ID.
    InvalidReference,
    /// A length or count field is invalid.
    InvalidLength,
    /// The input buffer was shorter than expected.
    TruncatedInput,
    /// An invalid anchor value was encountered.
    InvalidAnchor,
    /// A linear gradient must have at least two stops.
    InvalidStopCount,
    /// A 2D gradient must have at least one point.
    EmptyGradient,
    /// The icon ID is unknown.
    UnknownIcon,
    /// An error occurred in the underlying `value` module.
    ValueError(ValueError),
    /// A shape refers to a non-existent text ID.
    InvalidTextId,
}

impl From<ValueError> for TexturesError {
    fn from(err: ValueError) -> Self {
        TexturesError::ValueError(err)
    }
}

impl fmt::Display for TexturesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TexturesError::InvalidBuffer => write!(f, "Invalid buffer"),
            TexturesError::InvalidDiscriminant => write!(f, "Invalid discriminant"),
            TexturesError::InvalidReference => write!(f, "Invalid texture reference"),
            TexturesError::InvalidLength => write!(f, "Invalid length"),
            TexturesError::TruncatedInput => write!(f, "Truncated input"),
            TexturesError::InvalidAnchor => write!(f, "Invalid anchor value"),
            TexturesError::InvalidStopCount => write!(f, "Invalid stop count (must be >= 2)"),
            TexturesError::EmptyGradient => write!(f, "Empty gradient points"),
            TexturesError::UnknownIcon => write!(f, "Unknown icon ID"),
            TexturesError::ValueError(err) => write!(f, "Value error: {}", err),
            TexturesError::InvalidTextId => write!(f, "Invalid text reference"),
        }
    }
}
