use alloc::vec::Vec;
use super::TimerConfigurationsError;
use crate::timer_configuration::encoder::{encode_timer6, encode_timer8, encode_timer12};

/// Encodes a value into a variable-length counter format.
///
/// Values >= 255 are represented by multiple bytes of 255 followed by the remainder.
pub fn encode_var_counter(mut value: usize, buffer: &mut [u8]) -> Result<usize, TimerConfigurationsError> {
    let mut cursor = 0;
    while value >= 255 {
        if cursor >= buffer.len() {
            return Err(TimerConfigurationsError::BufferTooSmall);
        }
        buffer[cursor] = 255;
        value -= 255;
        cursor += 1;
    }
    if cursor >= buffer.len() {
        return Err(TimerConfigurationsError::BufferTooSmall);
    }
    buffer[cursor] = value as u8;
    Ok(cursor + 1)
}

/// Parameters for creating a timer configuration.
#[derive(Debug, Clone, Copy)]
pub struct TimerConfigParams {
    /// The signed time offset in milliseconds.
    pub offset: i64,
    /// The signed duration in milliseconds.
    /// 0 = Clock, > 0 = Countdown, < 0 = Count-up.
    pub duration: i64,
}

impl PartialEq for TimerConfigParams {
    fn eq(&self, other: &Self) -> bool {
        self.duration == other.duration && self.offset == other.offset
    }
}

impl Eq for TimerConfigParams {}

fn get_byte_length(i: i64, offset: i64) -> (i64, usize){
    if i >= -8_388_608 && i <= 8_388_607 {
        (offset, 6)
    } else if i >= -2_147_483_648 && i <= 2_147_483_647 {
        (offset, 8)
    } else if i >= -140_737_488_355_328 && i <= 140_737_488_355_327 {
        (offset, 12)
    } else {
        (offset, 16)
    }
}

fn get_timer_type(params: &TimerConfigParams) -> (i64, usize) {
    let off = params.offset;
    let dur = params.duration;
    get_byte_length(if dur != 0 {dur} else {off}, off)
}

/// Creates a compact configurations buffer from a list of timer parameters.
///
/// Automatically categorizes timers into 6, 8, or 12-byte formats based on their values
/// and applies modulo logic to offsets of countdown/count-up timers.
/// Equivalent timers are merged to save space.
///
/// Returns the total size written and a vector of global positions for each input timer.
pub fn create_configurations_buffer(
    timers: &[TimerConfigParams],
    buffer: &mut [u8],
) -> Result<(usize, Vec<u16>), TimerConfigurationsError> {
    let mut unique_timers: Vec<(TimerConfigParams, i64, usize)> = Vec::new();
    let mut mapping: Vec<usize> = Vec::with_capacity(timers.len());

    for t in timers {
        let mut found = None;
        for (i, (ut, _, _)) in unique_timers.iter().enumerate() {
            if ut == t {
                found = Some(i);
                break;
            }
        }
        if let Some(i) = found {
            mapping.push(i);
        } else {
            let (off, size) = get_timer_type(t);
            mapping.push(unique_timers.len());
            unique_timers.push((*t, off, size));
        }
    }

    let mut count6 = 0;
    let mut count8 = 0;
    let mut count12 = 0;

    for &(_, _, size) in &unique_timers {
        match size {
            6 => count6 += 1,
            8 => count8 += 1,
            12 => count12 += 1,
            16 => return Err(TimerConfigurationsError::ValueOutOfRange),
            _ => unreachable!(),
        }
    }

    let mut cursor = 0;

    // Write counters
    cursor += encode_var_counter(count6, &mut buffer[cursor..])?;
    cursor += encode_var_counter(count8, &mut buffer[cursor..])?;
    cursor += encode_var_counter(count12, &mut buffer[cursor..])?;

    let mut unique_to_global = Vec::with_capacity(unique_timers.len());
    for _ in 0..unique_timers.len() {
        unique_to_global.push(0u16);
    }

    let mut p6 = 0;
    let mut p8 = count6;
    let mut p12 = count6 + count8;

    // 6-byte timer data
    for (i, &(t, off, size)) in unique_timers.iter().enumerate() {
        if size == 6 {
            if cursor + 6 > buffer.len() {
                return Err(TimerConfigurationsError::BufferTooSmall);
            }
            encode_timer6(off, t.duration, &mut buffer[cursor..cursor + 6])
                .map_err(|_| TimerConfigurationsError::ValueOutOfRange)?;
            unique_to_global[i] = p6 as u16;
            p6 += 1;
            cursor += 6;
        }
    }

    // 8-byte timer data
    for (i, &(t, off, size)) in unique_timers.iter().enumerate() {
        if size == 8 {
            if cursor + 8 > buffer.len() {
                return Err(TimerConfigurationsError::BufferTooSmall);
            }
            encode_timer8(off, t.duration, &mut buffer[cursor..cursor + 8])
                .map_err(|_| TimerConfigurationsError::ValueOutOfRange)?;
            unique_to_global[i] = p8 as u16;
            p8 += 1;
            cursor += 8;
        }
    }

    // 12-byte timer data
    for (i, &(t, off, size)) in unique_timers.iter().enumerate() {
        if size == 12 {
            if cursor + 12 > buffer.len() {
                return Err(TimerConfigurationsError::BufferTooSmall);
            }
            encode_timer12(off, t.duration, &mut buffer[cursor..cursor + 12])
                .map_err(|_| TimerConfigurationsError::ValueOutOfRange)?;
            unique_to_global[i] = p12 as u16;
            p12 += 1;
            cursor += 12;
        }
    }

    let mut result_positions = Vec::with_capacity(timers.len());
    for &unique_idx in &mapping {
        result_positions.push(unique_to_global[unique_idx]);
    }

    Ok((cursor, result_positions))
}
