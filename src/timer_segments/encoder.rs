use alloc::vec::Vec;
use alloc::vec;
use super::TimerSegmentsError;
use crate::textures::{Canvas, encoder::encode_canvas};

pub fn create_timer_segments_buffer(
    id_len: usize,
    restart: bool,
    starting_id: u32,
    raw_segments: &[(u64, Canvas)],
    composed_segments: &[(u8, Vec<u32>)],
    buffer: &mut [u8],
) -> Result<usize, TimerSegmentsError> {
    let mut cursor = 0;

    // Header
    if cursor >= buffer.len() {
        return Err(TimerSegmentsError::BufferTooSmall);
    }
    let mut settings = (id_len - 1) as u8;
    if restart {
        settings |= 0x04;
    }
    buffer[cursor] = settings;
    cursor += 1;

    if cursor + id_len > buffer.len() {
        return Err(TimerSegmentsError::BufferTooSmall);
    }
    encode_le(starting_id as u64, &mut buffer[cursor..cursor + id_len]);
    cursor += id_len;

    // Payload
    let n = raw_segments.len() + composed_segments.len();
    if n > (1u64 << (id_len * 8)) as usize {
        return Err(TimerSegmentsError::ValueOutOfRange);
    }
    cursor += encode_var_counter(n, &mut buffer[cursor..])?;

    if cursor + id_len > buffer.len() {
        return Err(TimerSegmentsError::BufferTooSmall);
    }
    encode_le(raw_segments.len() as u64, &mut buffer[cursor..cursor + id_len]);
    cursor += id_len;

    // Raw section
    let mut raw_payload = Vec::new();
    let mut raw_offsets = Vec::new();
    for (duration_ms, canvas) in raw_segments {
        let mut entry = vec![0u8; 8];
        encode_le(*duration_ms, &mut entry[0..8]);
        
        let mut canvas_buf = vec![0u8; 8192]; // Temporary buffer for canvas encoding
        // We use id_len for text_id_size as discussed
        let canvas_size = encode_canvas(canvas, &mut canvas_buf, id_len)
            .map_err(TimerSegmentsError::TexturesError)?;
        entry.extend_from_slice(&canvas_buf[..canvas_size]);
        
        raw_payload.extend_from_slice(&entry);
        raw_offsets.push(raw_payload.len());
    }

    if !raw_segments.is_empty() {
        let raw_offset_size = calculate_offset_size(raw_payload.len());
        if cursor >= buffer.len() {
            return Err(TimerSegmentsError::BufferTooSmall);
        }
        buffer[cursor] = raw_offset_size as u8;
        cursor += 1;

        for &off in &raw_offsets {
            if cursor + raw_offset_size > buffer.len() {
                return Err(TimerSegmentsError::BufferTooSmall);
            }
            encode_le(off as u64, &mut buffer[cursor..cursor + raw_offset_size]);
            cursor += raw_offset_size;
        }

        if cursor + raw_payload.len() > buffer.len() {
            return Err(TimerSegmentsError::BufferTooSmall);
        }
        buffer[cursor..cursor + raw_payload.len()].copy_from_slice(&raw_payload);
        cursor += raw_payload.len();
    }

    // Composed section
    let mut composed_payload = Vec::new();
    let mut composed_offsets = Vec::new();
    for (repetition_count, sequence) in composed_segments {
        let mut entry = Vec::new();
        entry.push(*repetition_count);
        entry.push(sequence.len() as u8);
        for &id in sequence {
            let mut id_buf = vec![0u8; id_len];
            encode_le(id as u64, &mut id_buf);
            entry.extend_from_slice(&id_buf);
        }
        composed_payload.extend_from_slice(&entry);
        composed_offsets.push(composed_payload.len());
    }

    if !composed_segments.is_empty() {
        let composed_offset_size = calculate_offset_size(composed_payload.len());
        if cursor >= buffer.len() {
            return Err(TimerSegmentsError::BufferTooSmall);
        }
        buffer[cursor] = composed_offset_size as u8;
        cursor += 1;

        for &off in &composed_offsets {
            if cursor + composed_offset_size > buffer.len() {
                return Err(TimerSegmentsError::BufferTooSmall);
            }
            encode_le(off as u64, &mut buffer[cursor..cursor + composed_offset_size]);
            cursor += composed_offset_size;
        }

        if cursor + composed_payload.len() > buffer.len() {
            return Err(TimerSegmentsError::BufferTooSmall);
        }
        buffer[cursor..cursor + composed_payload.len()].copy_from_slice(&composed_payload);
        cursor += composed_payload.len();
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

fn encode_var_counter(mut value: usize, buffer: &mut [u8]) -> Result<usize, TimerSegmentsError> {
    let mut cursor = 0;
    while value >= 255 {
        if cursor >= buffer.len() {
            return Err(TimerSegmentsError::BufferTooSmall);
        }
        buffer[cursor] = 255;
        value -= 255;
        cursor += 1;
    }
    if cursor >= buffer.len() {
        return Err(TimerSegmentsError::BufferTooSmall);
    }
    buffer[cursor] = value as u8;
    Ok(cursor + 1)
}

fn encode_le(mut val: u64, buffer: &mut [u8]) {
    for b in buffer.iter_mut() {
        *b = (val & 0xFF) as u8;
        val >>= 8;
    }
}
