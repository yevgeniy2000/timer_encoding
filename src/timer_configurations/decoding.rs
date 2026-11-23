use crate::timer_configuration::{Timer6, Timer8, Timer10, TimerRef};
use super::TimerConfigurationsError;

/// Management structure for reading multiple timer configurations from a single byte buffer.
///
/// The buffer contains variable-length counters for three types of timers (6, 8, and 10 bytes),
/// followed by the raw timer data segments.
#[derive(Debug)]
pub struct TimerConfigurations<'a> {
    buffer: &'a [u8],
    pub(super) count6: usize,
    pub(super) count8: usize,
    pub(super) count10: usize,
    pub(super) data6_offset: usize,
    pub(super) data8_offset: usize,
    pub(super) data10_offset: usize,
}

impl<'a> TimerConfigurations<'a> {
    /// Creates a new `TimerConfigurations` view from the provided byte buffer.
    ///
    /// Validates that the buffer contains valid counters and is large enough to hold
    /// the data for all declared timers.
    pub fn new(buffer: &'a [u8]) -> Result<Self, TimerConfigurationsError> {
        let mut cursor = 0;

        let (count6, bytes_read6) = decode_var_counter(&buffer[cursor..])?;
        cursor += bytes_read6;

        let (count8, bytes_read8) = decode_var_counter(&buffer[cursor..])?;
        cursor += bytes_read8;

        let (count10, bytes_read10) = decode_var_counter(&buffer[cursor..])?;
        cursor += bytes_read10;

        let data6_offset = cursor;
        let data8_offset = data6_offset + count6 * 6;
        let data10_offset = data8_offset + count8 * 8;
        let total_needed = data10_offset + count10 * 10;

        if buffer.len() < total_needed {
            return Err(TimerConfigurationsError::InconsistentLength);
        }

        Ok(Self {
            buffer,
            count6,
            count8,
            count10,
            data6_offset,
            data8_offset,
            data10_offset,
        })
    }

    /// Returns the total number of all timers in the buffer.
    ///
    /// The count is limited to `u16::MAX`.
    pub fn total_count(&self) -> Result<u16, TimerConfigurationsError> {
        let total = self.count6
            .checked_add(self.count8)
            .and_then(|t| t.checked_add(self.count10))
            .ok_or(TimerConfigurationsError::ValueOutOfRange)?;
        
        if total > u16::MAX as usize {
            return Err(TimerConfigurationsError::ValueOutOfRange);
        }
        
        Ok(total as u16)
    }

    /// Returns the timer configuration at the specified global position.
    ///
    /// The position is null-based across all timer groups (6-byte, then 8-byte, then 10-byte).
    pub fn get(&self, position: u16) -> Result<TimerRef<'a>, TimerConfigurationsError> {
        let pos = position as usize;
        if pos < self.count6 {
            let offset = self.data6_offset + pos * 6;
            let slice = &self.buffer[offset..offset + 6];
            let timer = Timer6::new(slice).map_err(|_| TimerConfigurationsError::InvalidBuffer)?;
            Ok(TimerRef::Timer6(timer))
        } else if pos < self.count6 + self.count8 {
            let rel_pos = pos - self.count6;
            let offset = self.data8_offset + rel_pos * 8;
            let slice = &self.buffer[offset..offset + 8];
            let timer = Timer8::new(slice).map_err(|_| TimerConfigurationsError::InvalidBuffer)?;
            Ok(TimerRef::Timer8(timer))
        } else if pos < self.count6 + self.count8 + self.count10 {
            let rel_pos = pos - self.count6 - self.count8;
            let offset = self.data10_offset + rel_pos * 10;
            let slice = &self.buffer[offset..offset + 10];
            let timer = Timer10::new(slice).map_err(|_| TimerConfigurationsError::InvalidBuffer)?;
            Ok(TimerRef::Timer10(timer))
        } else {
            Err(TimerConfigurationsError::PositionOutOfBounds)
        }
    }

    /// Returns the raw bytes of the timer configuration at the specified global position.
    pub fn get_raw(&self, position: u16) -> Result<&'a [u8], TimerConfigurationsError> {
        let pos = position as usize;
        if pos < self.count6 {
            let offset = self.data6_offset + pos * 6;
            Ok(&self.buffer[offset..offset + 6])
        } else if pos < self.count6 + self.count8 {
            let rel_pos = pos - self.count6;
            let offset = self.data8_offset + rel_pos * 8;
            Ok(&self.buffer[offset..offset + 8])
        } else if pos < self.count6 + self.count8 + self.count10 {
            let rel_pos = pos - self.count6 - self.count8;
            let offset = self.data10_offset + rel_pos * 10;
            Ok(&self.buffer[offset..offset + 10])
        } else {
            Err(TimerConfigurationsError::PositionOutOfBounds)
        }
    }

    /// Returns the number of bytes required to represent a timer position.
    ///
    /// Calculated as `(total_count >> 8) + 1`.
    pub fn get_position_length(&self) -> u16 {
        match self.total_count() {
            Ok(count) => if count <= 256 { 1 } else { 2 },
            Err(_) => 0,
        }
    }

    /// Returns the raw buffer containing the encoded configurations.
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }
}

pub(crate) fn decode_var_counter(buffer: &[u8]) -> Result<(usize, usize), TimerConfigurationsError> {
    let mut sum: usize = 0;
    let mut bytes_read = 0;
    for &b in buffer {
        bytes_read += 1;
        sum += b as usize;
        if b < 255 {
            return Ok((sum, bytes_read));
        }
    }
    Err(TimerConfigurationsError::InvalidCounter)
}
