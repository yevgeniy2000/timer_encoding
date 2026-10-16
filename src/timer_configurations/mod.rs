/// Error types for timer configuration management.
#[derive(Debug, PartialEq, Eq)]
pub enum TimerConfigurationsError {
    /// The provided buffer is invalid or contains malformed data.
    InvalidBuffer,
    /// A variable-length counter could not be decoded.
    InvalidCounter,
    /// The buffer length does not match the sum of decoded counters and timer data.
    InconsistentLength,
    /// The requested global position is out of bounds.
    PositionOutOfBounds,
    /// A value (e.g., total count) exceeds the allowed range.
    ValueOutOfRange,
    /// The target buffer is too small to hold the encoded data.
    BufferTooSmall,
}

pub mod decoding;
pub use decoding::TimerConfigurations;

#[cfg(feature = "encoder")]
pub mod encoder;

#[cfg(test)]
mod tests;
