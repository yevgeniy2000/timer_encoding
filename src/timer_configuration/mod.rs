//! Module for defining and handling timer configurations (6, 8, 10 bytes).
//!
//! This module enables efficient reading and writing of timer configurations
//! consisting of an offset and a duration. Three fixed-size formats are supported:
//! 6, 8, and 10 bytes.

mod decoding;
#[cfg(feature = "encoder")]
pub mod encoder;
#[cfg(test)]
mod tests;

use decoding::*;

/// Error types for timer configuration operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerConfigurationError {
    /// The provided data length is invalid for the timer type.
    InvalidLength,
    /// A value exceeds the representable range of the timer type.
    ValueOutOfRange,
    /// The target buffer is too small to hold the encoded timer.
    BufferTooSmall,
}

/// Trait for common properties of all timer configurations.
pub trait Timer {
    /// Returns the decoded offset in milliseconds.
    fn offset(&self) -> i64;
    /// Returns the decoded duration in milliseconds (including sign).
    fn duration(&self) -> i64;
    /// Returns true if the duration is 0 (Clock mode).
    fn is_clock(&self) -> bool {
        self.duration() == 0
    }
    /// Returns true if the duration is positive (Countdown).
    fn is_countdown(&self) -> bool {
        self.duration() > 0
    }
    /// Returns true if the duration is negative (Count-up).
    fn is_countup(&self) -> bool {
        self.duration() < 0
    }
    /// Returns the fixed storage size of the timer type in bytes.
    fn size(&self) -> usize;
}

/// A 6-byte timer configuration (24-bit offset, 24-bit duration).
pub struct Timer6<'a> {
    bytes: &'a [u8; 6],
}

impl<'a> Timer6<'a> {
    /// Creates a new `Timer6` from a 6-byte slice.
    pub fn new(bytes: &'a [u8]) -> Result<Self, TimerConfigurationError> {
        if bytes.len() != 6 {
            return Err(TimerConfigurationError::InvalidLength);
        }
        Ok(Self {
            bytes: bytes.try_into().map_err(|_| TimerConfigurationError::InvalidLength)?,
        })
    }

    /// Returns the underlying raw bytes.
    pub fn as_bytes(&self) -> &[u8; 6] {
        self.bytes
    }
}

impl Timer for Timer6<'_> {
    fn offset(&self) -> i64 {
        decode_i24_le(&self.bytes[0..3]) as i64
    }

    fn duration(&self) -> i64 {
        decode_i24_le(&self.bytes[3..6]) as i64
    }

    fn size(&self) -> usize {
        6
    }
}

/// An 8-byte timer configuration (32-bit offset, 32-bit duration).
pub struct Timer8<'a> {
    bytes: &'a [u8; 8],
}

impl<'a> Timer8<'a> {
    /// Creates a new `Timer8` from an 8-byte slice.
    pub fn new(bytes: &'a [u8]) -> Result<Self, TimerConfigurationError> {
        if bytes.len() != 8 {
            return Err(TimerConfigurationError::InvalidLength);
        }
        Ok(Self {
            bytes: bytes.try_into().map_err(|_| TimerConfigurationError::InvalidLength)?,
        })
    }

    /// Returns the underlying raw bytes.
    pub fn as_bytes(&self) -> &[u8; 8] {
        self.bytes
    }
}

impl Timer for Timer8<'_> {
    fn offset(&self) -> i64 {
        decode_i32_le(&self.bytes[0..4]) as i64
    }

    fn duration(&self) -> i64 {
        decode_i32_le(&self.bytes[4..8]) as i64
    }

    fn size(&self) -> usize {
        8
    }
}

/// A 12-byte timer configuration (48-bit offset, 48-bit duration).
pub struct Timer12<'a> {
    bytes: &'a [u8; 12],
}

impl<'a> Timer12<'a> {
    /// Creates a new `Timer12` from a 12-byte slice.
    pub fn new(bytes: &'a [u8]) -> Result<Self, TimerConfigurationError> {
        if bytes.len() != 12 {
            return Err(TimerConfigurationError::InvalidLength);
        }
        Ok(Self {
            bytes: bytes.try_into().map_err(|_| TimerConfigurationError::InvalidLength)?,
        })
    }

    /// Returns the underlying raw bytes.
    pub fn as_bytes(&self) -> &[u8; 12] {
        self.bytes
    }
}

impl Timer for Timer12<'_> {
    fn offset(&self) -> i64 {
        decode_i48_le(&self.bytes[0..6])
    }

    fn duration(&self) -> i64 {
        decode_i48_le(&self.bytes[6..12])
    }

    fn size(&self) -> usize {
        12
    }
}

/// A reference to any of the supported timer configuration types.
pub enum TimerRef<'a> {
    /// 6-byte timer.
    Timer6(Timer6<'a>),
    /// 8-byte timer.
    Timer8(Timer8<'a>),
    /// 12-byte timer.
    Timer12(Timer12<'a>),
}

impl Timer for TimerRef<'_> {
    fn offset(&self) -> i64 {
        match self {
            TimerRef::Timer6(t) => t.offset(),
            TimerRef::Timer8(t) => t.offset(),
            TimerRef::Timer12(t) => t.offset(),
        }
    }

    fn duration(&self) -> i64 {
        match self {
            TimerRef::Timer6(t) => t.duration(),
            TimerRef::Timer8(t) => t.duration(),
            TimerRef::Timer12(t) => t.duration(),
        }
    }

    fn size(&self) -> usize {
        match self {
            TimerRef::Timer6(t) => t.size(),
            TimerRef::Timer8(t) => t.size(),
            TimerRef::Timer12(t) => t.size(),
        }
    }
}
