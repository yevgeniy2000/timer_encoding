use super::TimerSegmentsError;
use crate::textures::Canvas;

#[derive(Debug)]
pub struct TimerSegments<'a> {
    pub(crate) buffer: &'a [u8],
    #[allow(dead_code)]
    pub(crate) settings: u8,
    pub(crate) starting_id: u32,
    pub(crate) id_len: usize,
    pub(crate) text_id_size: usize,
    pub(crate) restart: bool,

    pub(crate) n: usize,
    pub(crate) r: usize,
    #[allow(dead_code)]
    pub(crate) c: usize,

    pub(crate) raw_section: RawSection<'a>,
    pub(crate) composed_section: ComposedSection<'a>,

    pub(crate) texture_count: u16,
    pub(crate) text_count: u32,
}

#[derive(Debug)]
pub(crate) struct RawSection<'a> {
    pub(crate) offset_size: usize,
    pub(crate) offsets: &'a [u8],
    pub(crate) payload: &'a [u8],
}

#[derive(Debug)]
pub(crate) struct ComposedSection<'a> {
    pub(crate) offset_size: usize,
    pub(crate) offsets: &'a [u8],
    pub(crate) payload: &'a [u8],
}

#[derive(Debug, Clone)]
pub enum TimerSegmentView<'a> {
    Raw {
        duration_ms: u64,
        canvas: Canvas,
    },
    Composed {
        repetition_count: u8,
        sequence: ComposedSequence<'a>,
    },
}

#[derive(Debug, Clone)]
pub struct ComposedSequence<'a> {
    data: &'a [u8],
    id_len: usize,
}

impl<'a> ComposedSequence<'a> {
    pub fn len(&self) -> usize {
        self.data.len() / self.id_len
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<u32> {
        if index >= self.len() {
            return None;
        }
        let start = index * self.id_len;
        Some(decode_le(&self.data[start..start + self.id_len]) as u32)
    }

    pub fn iter(&self) -> ComposedSequenceIter<'a> {
        ComposedSequenceIter {
            sequence: self.clone(),
            index: 0,
        }
    }
}

pub struct ComposedSequenceIter<'a> {
    sequence: ComposedSequence<'a>,
    index: usize,
}

impl<'a> Iterator for ComposedSequenceIter<'a> {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        let val = self.sequence.get(self.index);
        if val.is_some() {
            self.index += 1;
        }
        val
    }
}

impl<'a> TimerSegments<'a> {
    /// Returns the total number of segments in this collection.
    pub fn count(&self) -> usize {
        self.n
    }
    /// Returns true if the segments should restart from the beginning after finishing.
    pub fn restart(&self) -> bool {
        self.restart
    }
    /// Returns the ID of the starting segment.
    pub fn starting_id(&self) -> u32 {
        self.starting_id
    }
    /// Returns the raw buffer containing the encoded segments.
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    pub fn new(buffer: &'a [u8], texture_count: u16, text_id_size: usize, text_count: u32) -> Result<Self, TimerSegmentsError> {
        let mut cursor = 0;

        if buffer.len() < 1 {
            return Err(TimerSegmentsError::InvalidBuffer);
        }

        let settings = buffer[cursor];
        cursor += 1;

        let id_len = ((settings & 0x03) + 1) as usize;
        let restart = (settings & 0x04) != 0;

        if (settings & 0xF8) != 0 {
            return Err(TimerSegmentsError::InvalidBuffer);
        }

        if cursor + id_len > buffer.len() {
            return Err(TimerSegmentsError::InconsistentLength);
        }

        let starting_id = decode_le(&buffer[cursor..cursor + id_len]) as u32;
        cursor += id_len;

        // Payload follows
        // 1. n: total segments (var-length)
        let (n, bytes_read) = decode_var_counter(&buffer[cursor..])?;
        cursor += bytes_read;

        // 2. r: number of raw segments (id_len bytes)
        if cursor + id_len > buffer.len() {
            return Err(TimerSegmentsError::InconsistentLength);
        }
        let r = decode_le(&buffer[cursor..cursor + id_len]) as usize;
        cursor += id_len;

        if r > n {
            return Err(TimerSegmentsError::ValueOutOfRange);
        }
        let c = n - r;

        // 3. Raw section
        let (raw_section, next_cursor) = if r > 0 {
            if cursor >= buffer.len() {
                return Err(TimerSegmentsError::InconsistentLength);
            }
            let raw_offset_size = buffer[cursor] as usize;
            cursor += 1;
            if raw_offset_size < 1 || raw_offset_size > 4 {
                return Err(TimerSegmentsError::UnsupportedConfiguration);
            }

            let raw_offsets_len = r * raw_offset_size;
            if cursor + raw_offsets_len > buffer.len() {
                return Err(TimerSegmentsError::InconsistentLength);
            }
            let raw_offsets = &buffer[cursor..cursor + raw_offsets_len];
            cursor += raw_offsets_len;

            let total_raw_payload_len = decode_le(&raw_offsets[(r - 1) * raw_offset_size..r * raw_offset_size]) as usize;
            if cursor + total_raw_payload_len > buffer.len() {
                return Err(TimerSegmentsError::InconsistentLength);
            }
            let raw_payload = &buffer[cursor..cursor + total_raw_payload_len];
            let next_cursor = cursor + total_raw_payload_len;

            let raw_section = RawSection {
                offset_size: raw_offset_size,
                offsets: raw_offsets,
                payload: raw_payload,
            };
            
            // Validate each raw segment
            for i in 0..r {
                let start = if i == 0 { 0 } else { 
                    decode_le(&raw_offsets[(i - 1) * raw_offset_size..i * raw_offset_size]) as usize
                };
                let end = decode_le(&raw_offsets[i * raw_offset_size..(i + 1) * raw_offset_size]) as usize;
                
                if end > raw_payload.len() || start > end {
                    return Err(TimerSegmentsError::InconsistentLength);
                }
                
                let segment_buffer = &raw_payload[start..end];
                if segment_buffer.len() < 10 { // duration(8) + element_count(2)
                    return Err(TimerSegmentsError::InvalidBuffer);
                }
                // let _duration = decode_le(&segment_buffer[0..8]);
                crate::textures::Canvas::decode(&segment_buffer[8..], text_id_size, texture_count, text_count)?;
            }

            (raw_section, next_cursor)
        } else {
            (RawSection {
                offset_size: 0,
                offsets: &[],
                payload: &[],
            }, cursor)
        };
        
        let mut cursor = next_cursor;

        // 4. Composed section
        let (composed_section, _final_cursor) = if c > 0 {
            if cursor >= buffer.len() {
                return Err(TimerSegmentsError::InconsistentLength);
            }
            let composed_offset_size = buffer[cursor] as usize;
            cursor += 1;
            if composed_offset_size < 1 || composed_offset_size > 4 {
                return Err(TimerSegmentsError::UnsupportedConfiguration);
            }

            let composed_offsets_len = c * composed_offset_size;
            if cursor + composed_offsets_len > buffer.len() {
                return Err(TimerSegmentsError::InconsistentLength);
            }
            let composed_offsets = &buffer[cursor..cursor + composed_offsets_len];
            cursor += composed_offsets_len;

            let total_composed_payload_len = decode_le(&composed_offsets[(c - 1) * composed_offset_size..c * composed_offset_size]) as usize;
            if cursor + total_composed_payload_len > buffer.len() {
                return Err(TimerSegmentsError::InconsistentLength);
            }
            let composed_payload = &buffer[cursor..cursor + total_composed_payload_len];
            let next_cursor = cursor + total_composed_payload_len;

            let composed_section = ComposedSection {
                offset_size: composed_offset_size,
                offsets: composed_offsets,
                payload: composed_payload,
            };
            
            // Validate composed segments references
            for i in 0..c {
                let start = if i == 0 { 0 } else { 
                    decode_le(&composed_offsets[(i - 1) * composed_offset_size..i * composed_offset_size]) as usize
                };
                let end = decode_le(&composed_offsets[i * composed_offset_size..(i + 1) * composed_offset_size]) as usize;
                
                if end > composed_payload.len() || start > end {
                    return Err(TimerSegmentsError::InconsistentLength);
                }
                
                let segment_buffer = &composed_payload[start..end];
                if segment_buffer.len() < 2 { // repetition_count(1) + sequence_len(1)
                    return Err(TimerSegmentsError::InvalidBuffer);
                }
                // let _repetition = segment_buffer[0];
                let (seq_len, bytes_read) = decode_var_counter(&segment_buffer[1..])?;
                
                if 1 + bytes_read + seq_len * id_len > segment_buffer.len() {
                    return Err(TimerSegmentsError::InconsistentLength);
                }
                
                let sequence_payload = &segment_buffer[1 + bytes_read .. 1 + bytes_read + seq_len * id_len];
                for j in 0..seq_len {
                    let ref_id = decode_le(&sequence_payload[j * id_len .. (j + 1) * id_len]) as u32;
                    if ref_id >= (r + i) as u32 {
                        return Err(TimerSegmentsError::InvalidReference);
                    }
                }
            }

            (composed_section, next_cursor)
        } else {
            (ComposedSection {
                offset_size: 0,
                offsets: &[],
                payload: &[],
            }, cursor)
        };

        Ok(Self {
            buffer,
            settings,
            starting_id,
            id_len,
            text_id_size,
            restart,
            n,
            r,
            c,
            raw_section,
            composed_section,
            texture_count,
            text_count,
        })
    }

    pub fn get_timer_segment(&self, id: u32) -> Result<TimerSegmentView<'a>, TimerSegmentsError> {
        let id = id as usize;
        if id < self.r {
            let start = if id == 0 { 0 } else {
                decode_le(&self.raw_section.offsets[(id - 1) * self.raw_section.offset_size..id * self.raw_section.offset_size]) as usize
            };
            let end = decode_le(&self.raw_section.offsets[id * self.raw_section.offset_size..(id + 1) * self.raw_section.offset_size]) as usize;
            let data = &self.raw_section.payload[start..end];
            
            if data.len() < 8 {
                return Err(TimerSegmentsError::InconsistentLength);
            }
            let duration_ms = decode_le(&data[0..8]);
            
            let text_id_size = self.text_id_size; 
            
            let (canvas, _) = Canvas::decode(&data[8..], text_id_size, self.texture_count, self.text_count)
                .map_err(TimerSegmentsError::TexturesError)?;
                
            Ok(TimerSegmentView::Raw { duration_ms, canvas })
        } else if id < self.n {
            let cid = id - self.r;
            let start = if cid == 0 { 0 } else {
                decode_le(&self.composed_section.offsets[(cid - 1) * self.composed_section.offset_size..cid * self.composed_section.offset_size]) as usize
            };
            let end = decode_le(&self.composed_section.offsets[cid * self.composed_section.offset_size..(cid + 1) * self.composed_section.offset_size]) as usize;
            let data = &self.composed_section.payload[start..end];
            
            if data.len() < 1 {
                return Err(TimerSegmentsError::InconsistentLength);
            }
            let repetition_count = data[0];
            
            if repetition_count == 0 {
                return Err(TimerSegmentsError::InvalidBuffer);
            }

            let sequence_data_len = data.len() - 1;
            if sequence_data_len % self.id_len != 0 {
                return Err(TimerSegmentsError::InconsistentLength);
            }
            
            let sequence_data = &data[1..];
            
            Ok(TimerSegmentView::Composed {
                repetition_count,
                sequence: ComposedSequence { data: sequence_data, id_len: self.id_len },
            })
        } else {
            Err(TimerSegmentsError::PositionOutOfBounds)
        }
    }

    pub fn get_duration(&self, id: u32) -> Result<u64, TimerSegmentsError> {
        self.get_duration_recursive(id, 0)
    }

    fn get_duration_recursive(&self, id: u32, depth: usize) -> Result<u64, TimerSegmentsError> {
        if depth > 32 {
            return Err(TimerSegmentsError::InvalidReference);
        }
        
        match self.get_timer_segment(id)? {
            TimerSegmentView::Raw { duration_ms, .. } => Ok(duration_ms),
            TimerSegmentView::Composed { repetition_count, sequence } => {
                let mut total: u64 = 0;
                for ref_id in sequence.iter() {
                    let d = self.get_duration_recursive(ref_id, depth + 1)?;
                    total = total.checked_add(d).ok_or(TimerSegmentsError::ArithmeticOverflow)?;
                }
                total.checked_mul(repetition_count as u64).ok_or(TimerSegmentsError::ArithmeticOverflow)
            }
        }
    }

    pub fn get_remaining_duration(&self, time_since_start_ms: u64) -> Result<u64, TimerSegmentsError> {
        let total_duration = self.get_duration(self.starting_id)?;
        if total_duration == 0 {
            return Ok(0);
        }

        let time = if self.restart {
            time_since_start_ms % total_duration
        } else {
            if time_since_start_ms >= total_duration {
                return Ok(0);
            }
            time_since_start_ms
        };

        self.get_remaining_duration_recursive(self.starting_id, time, 0)
    }

    fn get_remaining_duration_recursive(&self, id: u32, time_ms: u64, depth: usize) -> Result<u64, TimerSegmentsError> {
        if depth > 32 {
            return Err(TimerSegmentsError::InvalidReference);
        }

        match self.get_timer_segment(id)? {
            TimerSegmentView::Raw { duration_ms, .. } => {
                Ok(duration_ms.saturating_sub(time_ms))
            }
            TimerSegmentView::Composed { repetition_count: _, sequence } => {
                let seq_duration = self.get_sequence_duration(&sequence, depth + 1)?;
                if seq_duration == 0 {
                    return Ok(0);
                }

                let time_in_seq = time_ms % seq_duration;
                let mut accumulated = 0u64;
                for ref_id in sequence.iter() {
                    let d = self.get_duration_recursive(ref_id, depth + 1)?;
                    if time_in_seq < accumulated + d {
                        return self.get_remaining_duration_recursive(ref_id, time_in_seq - accumulated, depth + 1);
                    }
                    accumulated += d;
                }
                Ok(0)
            }
        }
    }

    pub fn get_next_segment_change_time_since_start(&self, time_since_start_ms: u64) -> Result<Option<u64>, TimerSegmentsError> {
        let remaining = self.get_remaining_duration(time_since_start_ms)?;
        if remaining == 0 {
            let total_duration = self.get_duration(self.starting_id)?;
            if !self.restart || total_duration == 0 {
                return Ok(None);
            }
            // If at the end and restart is true, next change is at the end of the next cycle's first segment?
            // Actually, if we are EXACTLY at the end, the change just happened.
            // But let's say we want the NEXT one.
            return Ok(Some(time_since_start_ms.saturating_add(self.get_remaining_duration(0)?)));
        }
        Ok(Some(time_since_start_ms.saturating_add(remaining)))
    }

    pub fn get_timer_segment_id_by_time_since_start(&self, time_since_start_ms: u64) -> Result<u32, TimerSegmentsError> {
        let total_duration = self.get_duration(self.starting_id)?;
        
        let time = if self.restart {
            if total_duration == 0 {
                0
            } else {
                time_since_start_ms % total_duration
            }
        } else {
            if time_since_start_ms >= total_duration {
                // If playback ended and no restart, return final raw segment
                return self.get_final_raw_segment_id(self.starting_id);
            }
            time_since_start_ms
        };

        self.resolve_id_at_time(self.starting_id, time, 0)
    }

    fn resolve_id_at_time(&self, id: u32, time_ms: u64, depth: usize) -> Result<u32, TimerSegmentsError> {
        if depth > 32 {
            return Err(TimerSegmentsError::InvalidReference);
        }

        match self.get_timer_segment(id)? {
            TimerSegmentView::Raw { .. } => Ok(id),
            TimerSegmentView::Composed { repetition_count: _, sequence } => {
                let seq_duration = self.get_sequence_duration(&sequence, depth + 1)?;
                if seq_duration == 0 {
                    // Fallback for zero-duration sequence: return the first raw segment if possible
                    if let Some(first_id) = sequence.get(0) {
                        return self.resolve_id_at_time(first_id, 0, depth + 1);
                    } else {
                        return Err(TimerSegmentsError::InvalidBuffer);
                    }
                }
                
                let time_in_seq = time_ms % seq_duration;
                let mut accumulated = 0u64;
                for ref_id in sequence.iter() {
                    let d = self.get_duration_recursive(ref_id, depth + 1)?;
                    if time_in_seq < accumulated + d {
                        return self.resolve_id_at_time(ref_id, time_in_seq - accumulated, depth + 1);
                    }
                    accumulated += d;
                }
                // Should not happen if time_in_seq < seq_duration
                Err(TimerSegmentsError::PositionOutOfBounds)
            }
        }
    }

    fn get_sequence_duration(&self, sequence: &ComposedSequence<'a>, depth: usize) -> Result<u64, TimerSegmentsError> {
        let mut total = 0u64;
        for ref_id in sequence.iter() {
            let d = self.get_duration_recursive(ref_id, depth)?;
            total = total.checked_add(d).ok_or(TimerSegmentsError::ArithmeticOverflow)?;
        }
        Ok(total)
    }

    fn get_final_raw_segment_id(&self, id: u32) -> Result<u32, TimerSegmentsError> {
        match self.get_timer_segment(id)? {
            TimerSegmentView::Raw { .. } => Ok(id),
            TimerSegmentView::Composed { sequence, .. } => {
                if sequence.is_empty() {
                    return Err(TimerSegmentsError::InvalidBuffer);
                }
                let last_id = sequence.get(sequence.len() - 1).unwrap();
                self.get_final_raw_segment_id(last_id)
            }
        }
    }
}

fn decode_var_counter(buffer: &[u8]) -> Result<(usize, usize), TimerSegmentsError> {
    let mut sum: usize = 0;
    let mut bytes_read = 0;
    for &b in buffer {
        bytes_read += 1;
        sum += b as usize;
        if b < 255 {
            return Ok((sum, bytes_read));
        }
    }
    Err(TimerSegmentsError::InvalidCounter)
}

fn decode_le(bytes: &[u8]) -> u64 {
    let mut val = 0u64;
    for (i, &b) in bytes.iter().enumerate() {
        val |= (b as u64) << (i * 8);
    }
    val
}
