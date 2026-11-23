pub mod decoding;
#[cfg(feature = "encoder")]
pub mod encoder;
pub mod creation;

#[cfg(test)]
mod tests;

pub use decoding::{TimerSegments, TimerSegmentView};
pub use creation::{TimerSegment, TimerSegmentHandle};
#[cfg(feature = "encoder")]
pub use creation::{TimerSequenceCollector, TimerSegmentIds};

/// Error types for timer segments operations.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TimerSegmentsError {
    /// The provided buffer is invalid or contains malformed data.
    InvalidBuffer,
    /// A variable-length counter could not be decoded.
    InvalidCounter,
    /// The buffer length does not match the sum of decoded counters and payload data.
    InconsistentLength,
    /// The requested position or ID is out of bounds.
    PositionOutOfBounds,
    /// A value exceeds the allowed range.
    ValueOutOfRange,
    /// The target buffer is too small to hold the encoded data.
    BufferTooSmall,
    /// A ComposedSegment contains an invalid reference.
    InvalidReference,
    /// Arithmetic overflow during duration calculation.
    ArithmeticOverflow,
    /// The configuration is not supported.
    UnsupportedConfiguration,
    /// A segment refers to a non-existent text ID.
    InvalidTextId,
    /// Error from the textures module.
    TexturesError(crate::textures::TexturesError),
}

impl From<crate::textures::TexturesError> for TimerSegmentsError {
    fn from(err: crate::textures::TexturesError) -> Self {
        TimerSegmentsError::TexturesError(err)
    }
}
