//! Modul zur Definition und Handhabung von Timer-Konfigurationen (6, 8, 10 Bytes).
//!
//! Dieses Modul ermöglicht das effiziente Lesen und Schreiben von Timer-Konfigurationen,
//! die aus einem Offset und einer Dauer bestehen. Es werden drei Formate mit fester
//! Größe unterstützt: 6, 8 und 10 Bytes.

mod decoding;
#[cfg(feature = "encoder")]
pub mod encoder;
#[cfg(test)]
mod tests;

use decoding::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerConfigurationError {
    InvalidLength,
    ValueOutOfRange,
    BufferTooSmall,
}

/// Trait für gemeinsame Eigenschaften aller Timer-Konfigurationen.
pub trait Timer {
    /// Liefert den dekodierten Offset in Millisekunden.
    fn offset(&self) -> i64;
    /// Liefert die dekodierte Dauer in Millisekunden (einschließlich Vorzeichen).
    fn duration(&self) -> i64;
    /// Liefert true, wenn die Dauer 0 ist (Uhr-Modus).
    fn is_clock(&self) -> bool {
        self.duration() == 0
    }
    /// Liefert true, wenn die Dauer positiv ist (Countdown).
    fn is_countdown(&self) -> bool {
        self.duration() > 0
    }
    /// Liefert true, wenn die Dauer negativ ist (Count-up).
    fn is_countup(&self) -> bool {
        self.duration() < 0
    }
    /// Liefert die feste Speichergröße des jeweiligen Typs.
    fn size(&self) -> usize;
}

pub struct Timer6<'a> {
    bytes: &'a [u8; 6],
}

impl<'a> Timer6<'a> {
    pub fn new(bytes: &'a [u8]) -> Result<Self, TimerConfigurationError> {
        if bytes.len() != 6 {
            return Err(TimerConfigurationError::InvalidLength);
        }
        Ok(Self {
            bytes: bytes.try_into().map_err(|_| TimerConfigurationError::InvalidLength)?,
        })
    }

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

pub struct Timer8<'a> {
    bytes: &'a [u8; 8],
}

impl<'a> Timer8<'a> {
    pub fn new(bytes: &'a [u8]) -> Result<Self, TimerConfigurationError> {
        if bytes.len() != 8 {
            return Err(TimerConfigurationError::InvalidLength);
        }
        Ok(Self {
            bytes: bytes.try_into().map_err(|_| TimerConfigurationError::InvalidLength)?,
        })
    }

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

pub struct Timer10<'a> {
    bytes: &'a [u8; 10],
}

impl<'a> Timer10<'a> {
    pub fn new(bytes: &'a [u8]) -> Result<Self, TimerConfigurationError> {
        if bytes.len() != 10 {
            return Err(TimerConfigurationError::InvalidLength);
        }
        Ok(Self {
            bytes: bytes.try_into().map_err(|_| TimerConfigurationError::InvalidLength)?,
        })
    }

    pub fn as_bytes(&self) -> &[u8; 10] {
        self.bytes
    }
}

impl Timer for Timer10<'_> {
    fn offset(&self) -> i64 {
        decode_i40_le(&self.bytes[0..5])
    }

    fn duration(&self) -> i64 {
        decode_i40_le(&self.bytes[5..10])
    }

    fn size(&self) -> usize {
        10
    }
}

pub enum TimerRef<'a> {
    Timer6(Timer6<'a>),
    Timer8(Timer8<'a>),
    Timer10(Timer10<'a>),
}

impl Timer for TimerRef<'_> {
    fn offset(&self) -> i64 {
        match self {
            TimerRef::Timer6(t) => t.offset(),
            TimerRef::Timer8(t) => t.offset(),
            TimerRef::Timer10(t) => t.offset(),
        }
    }

    fn duration(&self) -> i64 {
        match self {
            TimerRef::Timer6(t) => t.duration(),
            TimerRef::Timer8(t) => t.duration(),
            TimerRef::Timer10(t) => t.duration(),
        }
    }

    fn size(&self) -> usize {
        match self {
            TimerRef::Timer6(t) => t.size(),
            TimerRef::Timer8(t) => t.size(),
            TimerRef::Timer10(t) => t.size(),
        }
    }
}
