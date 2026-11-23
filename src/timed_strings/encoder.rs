use super::{TimedStringsError};
use crate::timer_configurations::encoder::encode_var_counter;

/// Creates a serialized `TimedStrings` buffer from the provided entry lists.
///
/// # Arguments
/// * `timer_strings`: A list of (format_byte, timer_id) pairs.
/// * `raw_strings`: A list of UTF-8 literal string slices.
/// * `composed_strings`: A list of ID sequences, where each sequence represents a concatenation.
/// * `timer_id_width`: The width in bytes (1-8) used to encode `timer_id` values.
/// * `buffer`: The target byte slice to write the serialized data into.
///
/// # Returns
/// The total number of bytes written to the buffer, or a `TimedStringsError` if the
/// buffer is too small or the configuration is invalid.
///
/// # Invariants
/// Composed strings must only reference IDs strictly smaller than their own ID.
/// Global IDs are assigned in the order: TimerStrings, then RawStrings, then ComposedStrings.
pub fn create_timed_strings_buffer(
    timer_strings: &[(u8, u16)],
    raw_strings: &[&str],
    composed_strings: &[&[u16]],
    timer_id_width: usize,
    buffer: &mut [u8],
) -> Result<usize, TimedStringsError> {
    let t = timer_strings.len();
    let r = raw_strings.len();
    let c = composed_strings.len();
    let n = t + r + c;

    if n > 65536 {
        return Err(TimedStringsError::ValueOutOfRange);
    }

    let string_id_size = if n <= 256 { 1 } else { 2 };

    let mut cursor = 0;

    // 0. Settings (timer_id_width)
    if cursor >= buffer.len() {
        return Err(TimedStringsError::BufferTooSmall);
    }
    buffer[cursor] = (timer_id_width - 1) as u8;
    cursor += 1;

    // 1. Total count N (var-length)
    cursor += encode_var_counter(n, &mut buffer[cursor..]).map_err(|_| TimedStringsError::BufferTooSmall)?;

    // 2. t (STRING_ID_SIZE bytes)
    if cursor + string_id_size > buffer.len() {
        return Err(TimedStringsError::BufferTooSmall);
    }
    encode_le(t as u64, &mut buffer[cursor..cursor + string_id_size]);
    cursor += string_id_size;

    // 3. r (STRING_ID_SIZE bytes)
    if cursor + string_id_size > buffer.len() {
        return Err(TimedStringsError::BufferTooSmall);
    }
    encode_le(r as u64, &mut buffer[cursor..cursor + string_id_size]);
    cursor += string_id_size;

    // 4. TimerString records
    let timer_record_size = 1 + timer_id_width;
    for &(format, timer_id) in timer_strings {
        if cursor + timer_record_size > buffer.len() {
            return Err(TimedStringsError::BufferTooSmall);
        }
        buffer[cursor] = format;
        encode_le(timer_id as u64, &mut buffer[cursor + 1 .. cursor + 1 + timer_id_width]);
        cursor += timer_record_size;
    }

    // 5. RawString section
    let total_raw_payload_len: usize = raw_strings.iter().map(|s| s.len()).sum();
    let raw_offset_size = calculate_offset_size(total_raw_payload_len);
    
    if cursor >= buffer.len() {
        return Err(TimedStringsError::BufferTooSmall);
    }
    buffer[cursor] = raw_offset_size as u8;
    cursor += 1;

    let mut current_raw_offset = 0;
    for s in raw_strings {
        if cursor + raw_offset_size > buffer.len() {
            return Err(TimedStringsError::BufferTooSmall);
        }
        current_raw_offset += s.len();
        encode_le(current_raw_offset as u64, &mut buffer[cursor..cursor + raw_offset_size]);
        cursor += raw_offset_size;
    }

    for s in raw_strings {
        if cursor + s.len() > buffer.len() {
            return Err(TimedStringsError::BufferTooSmall);
        }
        buffer[cursor..cursor + s.len()].copy_from_slice(s.as_bytes());
        cursor += s.len();
    }

    // 6. ComposedString section
    let total_composed_payload_len = composed_strings.iter().map(|refs| refs.len() * string_id_size).sum();
    let composed_offset_size = calculate_offset_size(total_composed_payload_len);

    if cursor >= buffer.len() {
        return Err(TimedStringsError::BufferTooSmall);
    }
    buffer[cursor] = composed_offset_size as u8;
    cursor += 1;

    let mut current_composed_offset = 0;
    for (i, refs) in composed_strings.iter().enumerate() {
        let global_id = t + r + i;
        if cursor + composed_offset_size > buffer.len() {
            return Err(TimedStringsError::BufferTooSmall);
        }
        current_composed_offset += refs.len() * string_id_size;
        encode_le(current_composed_offset as u64, &mut buffer[cursor..cursor + composed_offset_size]);
        cursor += composed_offset_size;

        // Validate references
        for &ref_id in *refs {
            if ref_id as usize >= global_id {
                return Err(TimedStringsError::InvalidReference);
            }
        }
    }

    for refs in composed_strings {
        for &ref_id in *refs {
            if cursor + string_id_size > buffer.len() {
                return Err(TimedStringsError::BufferTooSmall);
            }
            encode_le(ref_id as u64, &mut buffer[cursor..cursor + string_id_size]);
            cursor += string_id_size;
        }
    }

    Ok(cursor)
}

fn calculate_offset_size(len: usize) -> usize {
    if len <= 0xFF {
        1
    } else if len <= 0xFFFF {
        2
    } else if len <= 0xFFFFFF {
        3
    } else {
        4
    }
}

fn encode_le(mut val: u64, buffer: &mut [u8]) {
    for b in buffer.iter_mut() {
        *b = (val & 0xFF) as u8;
        val >>= 8;
    }
}
