pub mod decoding;
#[cfg(feature = "encoder")]
pub mod encoder;
pub mod creation;

#[cfg(test)]
mod tests;

pub use decoding::TimedStrings;
pub use creation::{TimedString, TimedStringHandle};
#[cfg(feature = "encoder")]
pub use creation::{TimedStringCollector, TimedStringIds};
use crate::time_format::DateTimeValue;

/// Trait for providing timer values at a specific time.
pub trait TimerProvider {
    /// Returns the value of the timer with the given ID at the specified time.
    fn get_timer_value(&self, timer_id: u16, time: i64) -> Option<DateTimeValue>;
}

/// Error types for timed string operations.
#[derive(Debug, PartialEq, Eq)]
pub enum TimedStringsError {
    /// The provided buffer is invalid or contains malformed data.
    InvalidBuffer,
    /// A variable-length counter could not be decoded.
    InvalidCounter,
    /// The buffer length does not match the sum of decoded counters and payload data.
    InconsistentLength,
    /// The requested global position or ID is out of bounds.
    PositionOutOfBounds,
    /// A value (e.g., total count or offset) exceeds the allowed range.
    ValueOutOfRange,
    /// The target buffer is too small to hold the encoded or resolved data.
    BufferTooSmall,
    /// A RawString contains invalid UTF-8 bytes.
    InvalidUTF8,
    /// A ComposedString contains an invalid reference (e.g., forward or self-reference).
    InvalidReference,
    /// An error occurred while retrieving a timer value from the provider.
    TimerError,
    /// An error occurred during string formatting.
    FormattingError,
    /// The configuration (e.g., ID width) is not supported.
    UnsupportedConfiguration,
    /// A TimerString refers to a non-existent timer ID.
    InvalidTimerId,
}

impl From<core::fmt::Error> for TimedStringsError {
    fn from(_: core::fmt::Error) -> Self {
        TimedStringsError::FormattingError
    }
}
