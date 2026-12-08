//! Functions for encoding timer configurations.

use super::TimerConfigurationError;

/// Encodes a 6-byte timer configuration (24-bit offset, 24-bit duration).
pub fn encode_timer6(offset: i64, duration: i64, buf: &mut [u8]) -> Result<(), TimerConfigurationError> {
    if buf.len() < 6 {
        return Err(TimerConfigurationError::BufferTooSmall);
    }
    encode_i24_le(offset, &mut buf[0..3])?;
    encode_i24_le(duration, &mut buf[3..6])?;
    Ok(())
}

/// Encodes an 8-byte timer configuration (32-bit offset, 32-bit duration).
pub fn encode_timer8(offset: i64, duration: i64, buf: &mut [u8]) -> Result<(), TimerConfigurationError> {
    if buf.len() < 8 {
        return Err(TimerConfigurationError::BufferTooSmall);
    }
    encode_i32_le(offset, &mut buf[0..4])?;
    encode_i32_le(duration, &mut buf[4..8])?;
    Ok(())
}

/// Encodes a 10-byte timer configuration (40-bit offset, 40-bit duration).
pub fn encode_timer12(offset: i64, duration: i64, buf: &mut [u8]) -> Result<(), TimerConfigurationError> {
    if buf.len() < 12 {
        return Err(TimerConfigurationError::BufferTooSmall);
    }
    encode_i48_le(offset, &mut buf[0..6])?;
    encode_i48_le(duration, &mut buf[6..12])?;
    Ok(())
}

fn encode_i24_le(val: i64, buf: &mut [u8]) -> Result<(), TimerConfigurationError> {
    if val < -8_388_608 || val > 8_388_607 {
        return Err(TimerConfigurationError::ValueOutOfRange);
    }
    let v = val as i32;
    buf[0] = v as u8;
    buf[1] = (v >> 8) as u8;
    buf[2] = (v >> 16) as u8;
    Ok(())
}

fn encode_i32_le(val: i64, buf: &mut [u8]) -> Result<(), TimerConfigurationError> {
    if val < (i32::MIN as i64) || val > (i32::MAX as i64) {
        return Err(TimerConfigurationError::ValueOutOfRange);
    }
    buf.copy_from_slice(&(val as i32).to_le_bytes());
    Ok(())
}

fn encode_i48_le(val: i64, buf: &mut [u8]) -> Result<(), TimerConfigurationError> {
    if val < -140_737_488_355_328 || val > 140_737_488_355_327 {
        return Err(TimerConfigurationError::ValueOutOfRange);
    }
    buf[0] = val as u8;
    buf[1] = (val >> 8) as u8;
    buf[2] = (val >> 16) as u8;
    buf[3] = (val >> 24) as u8;
    buf[4] = (val >> 32) as u8;
    buf[5] = (val >> 40) as u8;
    Ok(())
}
