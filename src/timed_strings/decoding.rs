use core::fmt::Write;
use super::{TimedStringsError, TimerProvider};
use crate::time_format::render_format;

/// A memory-efficient, binary-backed collection of strings and timer templates.
///
/// It supports three types of strings:
/// 1. `TimerString`: A template that renders a formatted timer value.
/// 2. `RawString`: A literal UTF-8 string.
/// 3. `ComposedString`: A sequence of references to other strings.
///
/// All strings are stored in a single byte buffer with optimized ID and offset widths.
#[derive(Debug)]
pub struct TimedStrings<'a> {
    pub(crate) buffer: &'a [u8],
    n: usize,
    t: usize,
    r: usize,
    c: usize,
    string_id_size: usize,
    timer_id_width: usize,
    
    pub(crate) timer_section: &'a [u8],
    pub(crate) raw_section: RawSection<'a>,
    pub(crate) composed_section: ComposedSection<'a>,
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

impl<'a> TimedStrings<'a> {
    /// Returns the total number of strings in this collection.
    pub fn count(&self) -> usize {
        self.n
    }

    /// Returns the total number of strings in this collection as a `usize`.
    pub fn total_count(&self) -> usize {
        self.n
    }

    /// Returns the size in bytes used for string IDs in this collection.
    pub fn string_id_size(&self) -> usize {
        self.string_id_size
    }

    /// Returns the raw buffer containing the encoded strings.
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }
    /// Initializes a `TimedStrings` collection from a serialized byte buffer.
    ///
    /// The `timer_id_width` must match the width used when the buffer was encoded.
    /// This method validates the entire buffer structure, including UTF-8 validity
    /// of raw strings and backward-reference invariants for composed strings.
    pub fn new(buffer: &'a [u8], timer_id_width: usize) -> Result<Self, TimedStringsError> {
        let mut cursor = 0;

        // 0. Settings (timer_id_width)
        if buffer.is_empty() {
            return Err(TimedStringsError::InconsistentLength);
        }
        let encoded_timer_id_width = (buffer[cursor] + 1) as usize;
        if encoded_timer_id_width != timer_id_width {
            return Err(TimedStringsError::UnsupportedConfiguration);
        }
        cursor += 1;

        // 1. Total number of strings N (var-length)
        let (n, bytes_read) = decode_var_counter(&buffer[cursor..])?;
        cursor += bytes_read;

        if n > 65536 {
            return Err(TimedStringsError::UnsupportedConfiguration);
        }

        let string_id_size = if n <= 256 { 1 } else { 2 };

        // 2. Number of TimerStrings t (STRING_ID_SIZE bytes)
        if cursor + string_id_size > buffer.len() {
            return Err(TimedStringsError::InconsistentLength);
        }
        let t = decode_le(&buffer[cursor..cursor + string_id_size]) as usize;
        cursor += string_id_size;

        // 3. Number of RawStrings r (STRING_ID_SIZE bytes)
        if cursor + string_id_size > buffer.len() {
            return Err(TimedStringsError::InconsistentLength);
        }
        let r = decode_le(&buffer[cursor..cursor + string_id_size]) as usize;
        cursor += string_id_size;

        if t.checked_add(r).map_or(true, |sum| sum > n) {
            return Err(TimedStringsError::ValueOutOfRange);
        }
        let c = n - t - r;

        // 4. TimerString records
        let timer_record_size = 1 + timer_id_width;
        let timer_section_len = t * timer_record_size;
        if cursor + timer_section_len > buffer.len() {
            return Err(TimedStringsError::InconsistentLength);
        }
        let timer_section = &buffer[cursor..cursor + timer_section_len];
        cursor += timer_section_len;

        // 5. RawString section
        if cursor >= buffer.len() {
            return Err(TimedStringsError::InconsistentLength);
        }
        let raw_offset_size = buffer[cursor] as usize;
        cursor += 1;
        if raw_offset_size < 1 || raw_offset_size > 4 {
            return Err(TimedStringsError::UnsupportedConfiguration);
        }
        let raw_offsets_len = r * raw_offset_size;
        if cursor + raw_offsets_len > buffer.len() {
            return Err(TimedStringsError::InconsistentLength);
        }
        let raw_offsets = &buffer[cursor..cursor + raw_offsets_len];
        cursor += raw_offsets_len;

        let total_raw_payload_len = if r > 0 {
            decode_le(&raw_offsets[(r - 1) * raw_offset_size..r * raw_offset_size]) as usize
        } else {
            0
        };
        if cursor + total_raw_payload_len > buffer.len() {
            return Err(TimedStringsError::InconsistentLength);
        }
        let raw_payload = &buffer[cursor..cursor + total_raw_payload_len];
        cursor += total_raw_payload_len;

        // Validate raw offsets are monotonic
        let mut last_offset = 0;
        for i in 0..r {
            let off = decode_le(&raw_offsets[i * raw_offset_size..(i + 1) * raw_offset_size]) as usize;
            if off < last_offset {
                return Err(TimedStringsError::InconsistentLength);
            }
            last_offset = off;
        }

        // 6. ComposedString section
        if cursor >= buffer.len() {
            return Err(TimedStringsError::InconsistentLength);
        }
        let composed_offset_size = buffer[cursor] as usize;
        cursor += 1;
        if composed_offset_size < 1 || composed_offset_size > 4 {
            return Err(TimedStringsError::UnsupportedConfiguration);
        }
        let composed_offsets_len = c * composed_offset_size;
        if cursor + composed_offsets_len > buffer.len() {
            return Err(TimedStringsError::InconsistentLength);
        }
        let composed_offsets = &buffer[cursor..cursor + composed_offsets_len];
        cursor += composed_offsets_len;

        let total_composed_payload_len = if c > 0 {
            decode_le(&composed_offsets[(c - 1) * composed_offset_size..c * composed_offset_size]) as usize
        } else {
            0
        };
        if cursor + total_composed_payload_len > buffer.len() {
            return Err(TimedStringsError::InconsistentLength);
        }
        let composed_payload = &buffer[cursor..cursor + total_composed_payload_len];
        cursor += total_composed_payload_len;

        // Validate composed offsets are monotonic and divisible by string_id_size
        let mut last_offset = 0;
        for i in 0..c {
            let off = decode_le(&composed_offsets[i * composed_offset_size..(i + 1) * composed_offset_size]) as usize;
            if off < last_offset || (off - last_offset) % string_id_size != 0 {
                return Err(TimedStringsError::InconsistentLength);
            }
            last_offset = off;
        }

        // Check for trailing bytes
        if cursor != buffer.len() {
             return Err(TimedStringsError::InconsistentLength);
        }

        let instance = Self {
            buffer,
            n,
            t,
            r,
            c,
            string_id_size,
            timer_id_width,
            timer_section,
            raw_section: RawSection {
                offset_size: raw_offset_size,
                offsets: raw_offsets,
                payload: raw_payload,
            },
            composed_section: ComposedSection {
                offset_size: composed_offset_size,
                offsets: composed_offsets,
                payload: composed_payload,
            },
        };

        // Validate backward references and UTF-8
        instance.validate_all()?;

        Ok(instance)
    }

    fn validate_all(&self) -> Result<(), TimedStringsError> {
        // Validate RawStrings UTF-8
        for i in 0..self.r {
            self.get_raw(i)?;
        }

        // Validate ComposedStrings references
        for i in 0..self.c {
            let global_id = self.t + self.r + i;
            let refs = self.get_composed_refs(i)?;
            for ref_id in refs {
                if ref_id as usize >= global_id {
                    return Err(TimedStringsError::InvalidReference);
                }
                if ref_id as usize >= self.n {
                    return Err(TimedStringsError::PositionOutOfBounds);
                }
            }
        }
        Ok(())
    }

    /// Validates that all `TimerString` records refer to a valid `timer_id`.
    pub fn validate_timer_ids(&self, timer_count: u16) -> Result<(), TimedStringsError> {
        let record_size = 1 + self.timer_id_width;
        for i in 0..self.t {
            let offset = i * record_size;
            let timer_id = decode_le(&self.timer_section[offset + 1 .. offset + 1 + self.timer_id_width]) as u16;
            if timer_id >= timer_count {
                return Err(TimedStringsError::InvalidTimerId);
            }
        }
        Ok(())
    }

    fn get_raw(&self, index: usize) -> Result<&'a str, TimedStringsError> {
        let start = if index == 0 { 0 } else { 
            decode_le(&self.raw_section.offsets[(index - 1) * self.raw_section.offset_size .. index * self.raw_section.offset_size]) as usize
        };
        let end = decode_le(&self.raw_section.offsets[index * self.raw_section.offset_size .. (index + 1) * self.raw_section.offset_size]) as usize;
        
        let bytes = &self.raw_section.payload[start..end];
        core::str::from_utf8(bytes).map_err(|_| TimedStringsError::InvalidUTF8)
    }

    fn get_composed_refs(&self, index: usize) -> Result<ComposedRefs<'a>, TimedStringsError> {
        let start = if index == 0 { 0 } else { 
            decode_le(&self.composed_section.offsets[(index - 1) * self.composed_section.offset_size .. index * self.composed_section.offset_size]) as usize
        };
        let end = decode_le(&self.composed_section.offsets[index * self.composed_section.offset_size .. (index + 1) * self.composed_section.offset_size]) as usize;
        
        Ok(ComposedRefs {
            payload: &self.composed_section.payload[start..end],
            id_size: self.string_id_size,
        })
    }

    /// Resolves the string with the given `string_id` at the specified `time` into the provided output.
    ///
    /// The `provider` is used to retrieve values for any `TimerString` encountered.
    /// The resolution is performed without heap allocation in the core path.
    pub fn resolve_into<P: TimerProvider, W: Write>(&self, string_id: u16, time: i64, provider: &P, output: &mut W) -> Result<(), TimedStringsError> {
        self.resolve_recursive(string_id, time, provider, output, 0)
    }

    /// Resolves the string with the given `string_id` at the specified `time` into a new `String`.
    ///
    /// This is a convenience method that allocates memory. For allocation-free resolution,
    /// use `resolve_into`.
    pub fn resolve_to_string<P: TimerProvider>(&self, string_id: u16, time: i64, provider: &P) -> Result<alloc::string::String, TimedStringsError> {
        let mut s = alloc::string::String::new();
        self.resolve_into(string_id, time, provider, &mut s)?;
        Ok(s)
    }

    /// Calculates the number of UTF-8 bytes required to represent the resolved string.
    ///
    /// This can be used to pre-allocate an output buffer.
    pub fn required_capacity<P: TimerProvider>(&self, string_id: u16, time: i64, provider: &P) -> Result<usize, TimedStringsError> {
        struct SizeWriter(usize);
        impl Write for SizeWriter {
            fn write_str(&mut self, s: &str) -> core::fmt::Result {
                self.0 += s.len();
                Ok(())
            }
        }
        let mut sw = SizeWriter(0);
        self.resolve_into(string_id, time, provider, &mut sw)?;
        Ok(sw.0)
    }

    fn resolve_recursive<P: TimerProvider, W: Write>(&self, string_id: u16, time: i64, provider: &P, output: &mut W, depth: usize) -> Result<(), TimedStringsError> {
        if depth > 32 {
            return Err(TimedStringsError::InvalidReference); // Too deep
        }

        let id = string_id as usize;
        if id < self.t {
            // TimerString
            let record_size = 1 + self.timer_id_width;
            let offset = id * record_size;
            let format = self.timer_section[offset];
            let timer_id = decode_le(&self.timer_section[offset + 1 .. offset + 1 + self.timer_id_width]) as u16;
            
            let value = provider.get_timer_value(timer_id, time).ok_or(TimedStringsError::TimerError)?;
            render_format(value, format, output).map_err(|_| TimedStringsError::FormattingError)?;
        } else if id < self.t + self.r {
            // RawString
            let raw_idx = id - self.t;
            let s = self.get_raw(raw_idx)?;
            output.write_str(s)?;
        } else if id < self.n {
            // ComposedString
            let comp_idx = id - self.t - self.r;
            let refs = self.get_composed_refs(comp_idx)?;
            for ref_id in refs {
                self.resolve_recursive(ref_id, time, provider, output, depth + 1)?;
            }
        } else {
            return Err(TimedStringsError::PositionOutOfBounds);
        }
        Ok(())
    }
}

struct ComposedRefs<'a> {
    payload: &'a [u8],
    id_size: usize,
}

impl<'a> IntoIterator for ComposedRefs<'a> {
    type Item = u16;
    type IntoIter = ComposedRefsIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        ComposedRefsIter {
            payload: self.payload,
            id_size: self.id_size,
            cursor: 0,
        }
    }
}

struct ComposedRefsIter<'a> {
    payload: &'a [u8],
    id_size: usize,
    cursor: usize,
}

impl<'a> Iterator for ComposedRefsIter<'a> {
    type Item = u16;

    fn next(&mut self) -> Option<Self::Item> {
        if self.cursor + self.id_size > self.payload.len() {
            None
        } else {
            let id = decode_le(&self.payload[self.cursor..self.cursor + self.id_size]) as u16;
            self.cursor += self.id_size;
            Some(id)
        }
    }
}

fn decode_var_counter(buffer: &[u8]) -> Result<(usize, usize), TimedStringsError> {
    let mut sum: usize = 0;
    let mut bytes_read = 0;
    for &b in buffer {
        bytes_read += 1;
        sum += b as usize;
        if b < 255 {
            return Ok((sum, bytes_read));
        }
    }
    Err(TimedStringsError::InvalidCounter)
}

fn decode_le(bytes: &[u8]) -> u64 {
    let mut val: u64 = 0;
    for (i, &b) in bytes.iter().enumerate() {
        val |= (b as u64) << (i * 8);
    }
    val
}
