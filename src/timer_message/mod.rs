use crate::timer_configurations::{TimerConfigurations, TimerConfigurationsError};
use crate::timed_strings::{TimedStrings, TimedStringsError};
use crate::textures::{TexturesTable, TexturesError};
use crate::timer_segments::{TimerSegments, TimerSegmentsError};
#[cfg(feature = "encoder")]
use alloc::vec::Vec;
#[cfg(feature = "encoder")]
use alloc::vec;

#[derive(Debug, PartialEq, Eq)]
pub enum TimerMessageError {
    InvalidMagic,
    UnsupportedVersion,
    InvalidFlags,
    TruncatedMessage,
    InconsistentLength,
    TimerConfigurationsError(TimerConfigurationsError),
    TimedStringsError(TimedStringsError),
    TexturesError(TexturesError),
    TimerSegmentsError(TimerSegmentsError),
    ValueOutOfRange,
}

impl From<TimerConfigurationsError> for TimerMessageError {
    fn from(err: TimerConfigurationsError) -> Self {
        TimerMessageError::TimerConfigurationsError(err)
    }
}

impl From<TimedStringsError> for TimerMessageError {
    fn from(err: TimedStringsError) -> Self {
        TimerMessageError::TimedStringsError(err)
    }
}

impl From<TexturesError> for TimerMessageError {
    fn from(err: TexturesError) -> Self {
        TimerMessageError::TexturesError(err)
    }
}

impl From<TimerSegmentsError> for TimerMessageError {
    fn from(err: TimerSegmentsError) -> Self {
        TimerMessageError::TimerSegmentsError(err)
    }
}

#[derive(Debug)]
pub struct TimerMessage<'a> {
    pub playback_start_timestamp_ms: u64, //TODO
    pub timer_configurations: TimerConfigurations<'a>,
    pub timed_strings: TimedStrings<'a>,
    pub textures: TexturesTable,
    pub timer_segments: TimerSegments<'a>,
}

#[cfg(feature = "encoder")]
pub mod builder;

#[cfg(feature = "encoder")]
pub use builder::*;

#[cfg(feature = "encoder")]
#[derive(Debug, Clone)]
pub struct TimerMessageEncoder {
    pub playback_start_timestamp_ms: u64,
    pub timer_configurations: Vec<u8>,
    pub timed_strings: Vec<u8>,
    pub textures: Vec<u8>,
    pub timer_segments: Vec<u8>,
}

#[cfg(feature = "encoder")]
impl TimerMessageEncoder {
    pub fn new(
        playback_start_timestamp_ms: u64,
        timer_configurations: Vec<u8>,
        timed_strings: Vec<u8>,
        textures: Vec<u8>,
        timer_segments: Vec<u8>,
    ) -> Self {
        Self {
            playback_start_timestamp_ms,
            timer_configurations,
            timed_strings,
            textures,
            timer_segments,
        }
    }

    pub fn encode(self, buffer: &mut [u8]) -> Result<usize, TimerMessageError> {
        let body_length = 8
            + 4 + self.timer_configurations.len()
            + 4 + self.timed_strings.len()
            + 4 + self.textures.len()
            + 4 + self.timer_segments.len();

        if 10 + body_length > buffer.len() {
            return Err(TimerMessageError::TruncatedMessage); // Or a BufferTooSmall error
        }

        let body_length_u32 = body_length.try_into().map_err(|_| TimerMessageError::ValueOutOfRange)?;

        buffer[0..4].copy_from_slice(b"TMRM");
        buffer[4] = 0x01;
        buffer[5] = 0x00;
        buffer[6..10].copy_from_slice(&u32::to_le_bytes(body_length_u32));

        let mut cursor = 10;

        // 0. playback_start_timestamp_ms
        buffer[cursor..cursor + 8].copy_from_slice(&self.playback_start_timestamp_ms.to_le_bytes());
        cursor += 8;

        // 1. timer_configurations
        let len1 = self.timer_configurations.len() as u32;
        buffer[cursor..cursor + 4].copy_from_slice(&len1.to_le_bytes());
        cursor += 4;
        buffer[cursor..cursor + self.timer_configurations.len()].copy_from_slice(&self.timer_configurations);
        cursor += self.timer_configurations.len();

        // 2. timed_strings
        let len2 = self.timed_strings.len() as u32;
        buffer[cursor..cursor + 4].copy_from_slice(&len2.to_le_bytes());
        cursor += 4;
        buffer[cursor..cursor + self.timed_strings.len()].copy_from_slice(&self.timed_strings);
        cursor += self.timed_strings.len();

        // 3. textures
        let len3 = self.textures.len() as u32;
        buffer[cursor..cursor + 4].copy_from_slice(&len3.to_le_bytes());
        cursor += 4;
        buffer[cursor..cursor + self.textures.len()].copy_from_slice(&self.textures);
        cursor += self.textures.len();

        // 4. timer_segments
        let len4 = self.timer_segments.len() as u32;
        buffer[cursor..cursor + 4].copy_from_slice(&len4.to_le_bytes());
        cursor += 4;
        buffer[cursor..cursor + self.timer_segments.len()].copy_from_slice(&self.timer_segments);
        cursor += self.timer_segments.len();

        Ok(cursor)
    }
}

impl<'a> TimerMessage<'a> {
    pub fn decode(buffer: &'a [u8]) -> Result<(Self, usize), TimerMessageError> {
        if buffer.len() < 10 {
            return Err(TimerMessageError::TruncatedMessage);
        }

        if &buffer[0..4] != b"TMRM" {
            return Err(TimerMessageError::InvalidMagic);
        }

        if buffer[4] != 0x01 {
            return Err(TimerMessageError::UnsupportedVersion);
        }

        if buffer[5] != 0x00 {
            return Err(TimerMessageError::InvalidFlags);
        }

        let body_length = u32::from_le_bytes(buffer[6..10].try_into().unwrap()) as usize;
        if buffer.len() < 10 + body_length {
            return Err(TimerMessageError::TruncatedMessage);
        }

        let body = &buffer[10..10 + body_length];
        let mut cursor = 0;

        // 0. playback_start_timestamp_ms
        if cursor + 8 > body.len() {
            return Err(TimerMessageError::InconsistentLength);
        }
        let playback_start_timestamp_ms = u64::from_le_bytes(body[cursor..cursor + 8].try_into().unwrap());
        cursor += 8;

        // 1. timer_configurations
        if cursor + 4 > body.len() {
            return Err(TimerMessageError::InconsistentLength);
        }
        let config_len = u32::from_le_bytes(body[cursor..cursor + 4].try_into().unwrap()) as usize;
        cursor += 4;
        if cursor + config_len > body.len() {
            return Err(TimerMessageError::InconsistentLength);
        }
        let timer_configurations = TimerConfigurations::new(&body[cursor..cursor + config_len])?;
        cursor += config_len;

        // 2. timed_strings
        if cursor + 4 > body.len() {
            return Err(TimerMessageError::InconsistentLength);
        }
        let strings_len = u32::from_le_bytes(body[cursor..cursor + 4].try_into().unwrap()) as usize;
        cursor += 4;
        if cursor + strings_len > body.len() {
            return Err(TimerMessageError::InconsistentLength);
        }
        let timer_id_width = timer_configurations.get_position_length() as usize;
        let timed_strings = TimedStrings::new(&body[cursor..cursor + strings_len], timer_id_width)?;
        timed_strings.validate_timer_ids(timer_configurations.total_count().unwrap_or(0) as u16)?;
        cursor += strings_len;

        // 3. textures
        if cursor + 4 > body.len() {
            return Err(TimerMessageError::InconsistentLength);
        }
        let textures_len = u32::from_le_bytes(body[cursor..cursor + 4].try_into().unwrap()) as usize;
        cursor += 4;
        if cursor + textures_len > body.len() {
            return Err(TimerMessageError::InconsistentLength);
        }
        let text_id_size = timed_strings.string_id_size();
        let (textures, _consumed) = TexturesTable::decode(&body[cursor..cursor + textures_len], text_id_size, timed_strings.total_count() as u32)?;
        // We should allow consumed <= textures_len if we want to be robust, 
        // but the spec says it should be EXACTLY that many bytes.
        // Wait, if TexturesTable::decode uses exactly the slice we give it, it should be fine.
        // But maybe it returns less if it doesn't use everything?
        cursor += textures_len;

        // 4. timer_segments
        if cursor + 4 > body.len() {
            return Err(TimerMessageError::InconsistentLength);
        }
        let segments_len = u32::from_le_bytes(body[cursor..cursor + 4].try_into().unwrap()) as usize;
        cursor += 4;
        if cursor + segments_len > body.len() {
            return Err(TimerMessageError::InconsistentLength);
        }
        
        let timer_segments = TimerSegments::new(
            &body[cursor..cursor + segments_len], 
            textures.textures.len() as u16,
            timed_strings.string_id_size(),
            timed_strings.total_count() as u32
        )?;
        cursor += segments_len;

        if cursor != body_length {
            return Err(TimerMessageError::InconsistentLength);
        }

        Ok((
            Self {
                playback_start_timestamp_ms,
                timer_configurations,
                timed_strings,
                textures,
                timer_segments,
            },
            10 + body_length,
        ))
    }

    /// Encodes the timer message into the provided buffer.
    ///
    /// Available only when the `encoder` feature is enabled.
    #[cfg(feature = "encoder")]
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, TimerMessageError> {
        let mut textures_buf = vec![0u8; 1024 * 16]; 
        let text_id_size = self.timed_strings.string_id_size();
        let textures_size = crate::textures::encoder::encode_textures_table(&self.textures.textures, &mut textures_buf, text_id_size)?;
        
        let encoder = TimerMessageEncoder::new(
            self.playback_start_timestamp_ms,
            self.timer_configurations.buffer().to_vec(),
            self.timed_strings.buffer().to_vec(),
            textures_buf[..textures_size].to_vec(),
            self.timer_segments.buffer().to_vec(),
        );
        encoder.encode(buffer)
    }

    /// Returns the segment ID for the given absolute timestamp.
    pub fn get_timer_segment_id_at_timestamp(&self, timestamp_ms: u64) -> Result<u32, TimerMessageError> {
        if timestamp_ms < self.playback_start_timestamp_ms {
            // If requested time is before start, return the first segment at time 0
            return Ok(self.timer_segments.get_timer_segment_id_by_time_since_start(0)?);
        }
        let time_since_start_ms = timestamp_ms - self.playback_start_timestamp_ms;
        Ok(self.timer_segments.get_timer_segment_id_by_time_since_start(time_since_start_ms)?)
    }

    /// Returns the next timestamp when the segment will change.
    pub fn get_next_segment_change_timestamp(&self, current_timestamp_ms: u64) -> Result<Option<u64>, TimerMessageError> {
        let time_since_start_ms = current_timestamp_ms.saturating_sub(self.playback_start_timestamp_ms);
        let next_time_since_start = self.timer_segments.get_next_segment_change_time_since_start(time_since_start_ms)?;
        Ok(next_time_since_start.map(|t| self.playback_start_timestamp_ms + t))
    }

    /// Returns the remaining duration of the current segment at the given timestamp.
    pub fn get_remaining_segment_duration(&self, timestamp_ms: u64) -> Result<u64, TimerMessageError> {
        let time_since_start_ms = timestamp_ms.saturating_sub(self.playback_start_timestamp_ms);
        Ok(self.timer_segments.get_remaining_duration(time_since_start_ms)?)
    }

    /// Returns true if any element (segment, string, or dynamic value) has changed between the two timestamps.
    pub fn has_changed<P: crate::timed_strings::TimerProvider>(&self, timestamp_a: u64, timestamp_b: u64, provider: &P) -> bool {
        // 1. Check segment change
        let seg_a = self.get_timer_segment_id_at_timestamp(timestamp_a).ok();
        let seg_b = self.get_timer_segment_id_at_timestamp(timestamp_b).ok();
        if seg_a != seg_b {
            return true;
        }

        // 2. Check dynamic values in the current segment's canvas
        // This recursively checks all textures and timed strings used by the segment.
        let t1 = timestamp_a.saturating_sub(self.playback_start_timestamp_ms);
        let t2 = timestamp_b.saturating_sub(self.playback_start_timestamp_ms);
        
        if let Ok(segment_id) = self.get_timer_segment_id_at_timestamp(timestamp_a) {
            if let Ok(crate::timer_segments::TimerSegmentView::Raw { ref canvas, .. }) = self.timer_segments.get_timer_segment(segment_id) {
                if canvas_has_changed(canvas, t1, t2, t1, t2, &self.textures, &self.timed_strings, provider) {
                    return true;
                }
            }
        }

        false
    }

    /// Evaluates the active segment's canvas at the given timestamp.
    pub fn get_canvas_at_timestamp<P: crate::timed_strings::TimerProvider>(
        &self,
        timestamp_ms: u64,
        provider: &P,
    ) -> Result<crate::textures::EvaluatedCanvas, TimerMessageError> {
        let segment_id = self.get_timer_segment_id_at_timestamp(timestamp_ms)?;
        let view = self.timer_segments.get_timer_segment(segment_id).map_err(|e| TimerMessageError::TimerSegmentsError(e))?;
        
        match view {
            crate::timer_segments::TimerSegmentView::Raw { canvas, .. } => {
                let elements = canvas.evaluate(timestamp_ms.saturating_sub(self.playback_start_timestamp_ms), &self.textures, &self.timed_strings, provider, 0);
                Ok(crate::textures::EvaluatedCanvas { elements })
            }
            crate::timer_segments::TimerSegmentView::Composed { .. } => {
                // This shouldn't happen because get_timer_segment_id_at_timestamp resolves to Raw ID
                Err(TimerMessageError::InconsistentLength) 
            }
        }
    }
}

fn canvas_has_changed<P: crate::timed_strings::TimerProvider>(
    c: &crate::textures::Canvas,
    t1: u64,
    t2: u64,
    ts1: u64,
    ts2: u64,
    table: &crate::textures::TexturesTable,
    strings: &crate::timed_strings::TimedStrings,
    provider: &P,
) -> bool {
    for el in &c.elements {
        match el {
            crate::textures::CanvasElement::TexturedShape(ts) => {
                if shape_has_changed(&ts.shape, t1, t2, ts1, ts2, strings, provider) {
                    return true;
                }
                if let Some(tex) = table.textures.get(ts.texture_id as usize) {
                    if texture_has_changed(tex, t1, t2, ts1, ts2, table, strings, provider) {
                        return true;
                    }
                }
            }
            crate::textures::CanvasElement::Icon(_) => {}
        }
    }
    false
}

fn texture_has_changed<P: crate::timed_strings::TimerProvider>(
    texture: &crate::textures::Texture,
    t1: u64,
    t2: u64,
    ts1: u64,
    ts2: u64,
    table: &crate::textures::TexturesTable,
    strings: &crate::timed_strings::TimedStrings,
    provider: &P,
) -> bool {
    use crate::textures::Texture;
    match texture {
        Texture::Color(cv) => color_value_has_changed(cv, t1, t2),
        Texture::Gradient(g) => gradient_has_changed(g, t1, t2),
        Texture::Canvas(c) => canvas_has_changed(c, t1, t2, ts1, ts2, table, strings, provider),
    }
}

fn color_value_has_changed(cv: &crate::value::ColorValue, t1: u64, t2: u64) -> bool {
    cv.evaluate(t1) != cv.evaluate(t2)
}

fn position_value_has_changed(pv: &crate::value::PositionValue, t1: u64, t2: u64) -> bool {
    pv.evaluate(t1) != pv.evaluate(t2)
}

fn angle_value_has_changed(av: &crate::value::AngleValue, t1: u64, t2: u64) -> bool {
    av.evaluate(t1) != av.evaluate(t2)
}

fn gradient_has_changed(g: &crate::textures::Gradient, t1: u64, t2: u64) -> bool {
    use crate::textures::Gradient;
    match g {
        Gradient::Linear(lg) => {
            if angle_value_has_changed(&lg.direction, t1, t2) {
                return true;
            }
            for stop in &lg.stops {
                if color_value_has_changed(&stop.color, t1, t2) {
                    return true;
                }
            }
        }
        Gradient::TwoDimensional(tg) => {
            for point in &tg.points {
                if color_value_has_changed(&point.color, t1, t2) {
                    return true;
                }
            }
        }
    }
    false
}

fn shape_has_changed<P: crate::timed_strings::TimerProvider>(
    s: &crate::textures::Shape,
    t1: u64,
    t2: u64,
    ts1: u64,
    ts2: u64,
    strings: &crate::timed_strings::TimedStrings,
    provider: &P,
) -> bool {
    use crate::textures::Shape;
    match s {
        Shape::Text(ts) => {
            if position_value_has_changed(&ts.position, t1, t2) {
                return true;
            }
            for &sid in &ts.text_id {
                let res_a = strings.resolve_to_string(sid as u16, ts1 as i64, provider);
                let res_b = strings.resolve_to_string(sid as u16, ts2 as i64, provider);
                if res_a != res_b {
                    return true;
                }
            }
            false
        }
        Shape::Rect(rs) => position_value_has_changed(&rs.from, t1, t2) || position_value_has_changed(&rs.to, t1, t2),
        Shape::Line(ls) => position_value_has_changed(&ls.from, t1, t2) || position_value_has_changed(&ls.to, t1, t2),
        Shape::Circle(cs) => position_value_has_changed(&cs.center, t1, t2),
    }
}

#[cfg(test)]
pub mod tests;
