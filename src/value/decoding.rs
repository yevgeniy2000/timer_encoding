use super::color::{Color, StaticColorValue};
use super::position::{Position, StaticPositionValue};
use super::angle::{Angle, StaticAngleValue};
use super::time_based::{TimeBasedColorValue, TimeBasedPositionValue, TimeBasedAngleValue, Keyframe, ColorSegment, PositionSegment, AngleSegment};
use super::error::ValueError;
use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColorValue {
    Static(StaticColorValue),
    Dynamic(TimeBasedColorValue),
}

impl ColorValue {
    pub fn new_static(r: u8, g: u8, b: u8) -> Self {
        ColorValue::Static(StaticColorValue::new(Color::new(r, g, b)))
    }

    pub fn evaluate(&self, timestamp_ms: u64) -> Color {
        match self {
            ColorValue::Static(s) => s.color,
            ColorValue::Dynamic(d) => d.evaluate(timestamp_ms),
        }
    }

    pub fn decode(buffer: &[u8]) -> Result<(Self, usize), ValueError> {
        if buffer.len() < 4 {
            return Err(ValueError::InvalidBufferLength);
        }
        let period_ms = u32::from_le_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
        if period_ms == 0 {
            let (val, size) = StaticColorValue::decode(&buffer[4..])?;
            Ok((ColorValue::Static(val), 4 + size))
        } else {
            if buffer.len() < 10 { // period(4) + offset(4) + count(2)
                return Err(ValueError::InvalidBufferLength);
            }
            let offset_ms = u32::from_le_bytes([buffer[4], buffer[5], buffer[6], buffer[7]]);
            let count = u16::from_le_bytes([buffer[8], buffer[9]]) as usize;
            if count == 0 {
                return Err(ValueError::ValidationErr("Dynamic value must have at least one keyframe"));
            }

            let mut cursor = 10;
            let mut keyframes = Vec::with_capacity(count);
            let mut segments = Vec::with_capacity(if count > 0 { count - 1 } else { 0 });

            for i in 0..count {
                if buffer.len() < cursor + 7 { // time(4) + color(3)
                    return Err(ValueError::InvalidBufferLength);
                }
                let time_ms = u32::from_le_bytes([buffer[cursor], buffer[cursor+1], buffer[cursor+2], buffer[cursor+3]]);
                let r = buffer[cursor+4];
                let g = buffer[cursor+5];
                let b = buffer[cursor+6];
                keyframes.push(Keyframe { time_ms, value: Color::new(r, g, b) });
                cursor += 7;

                if i < count - 1 {
                    if buffer.len() < cursor + 1 {
                        return Err(ValueError::InvalidBufferLength);
                    }
                    segments.push(ColorSegment::decode(buffer[cursor]));
                    cursor += 1;
                }
            }

            let val = TimeBasedColorValue {
                period_ms,
                offset_ms,
                keyframes,
                segments,
            };
            val.validate()?;
            Ok((ColorValue::Dynamic(val), cursor))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PositionValue {
    Static(StaticPositionValue),
    Dynamic(TimeBasedPositionValue),
}

impl PositionValue {
    pub fn new_static(x: i16, y: i16) -> Self {
        PositionValue::Static(StaticPositionValue::new(Position::new(x, y)))
    }

    pub fn evaluate(&self, timestamp_ms: u64) -> Position {
        match self {
            PositionValue::Static(s) => s.position,
            PositionValue::Dynamic(d) => d.evaluate(timestamp_ms),
        }
    }

    pub fn decode(buffer: &[u8]) -> Result<(Self, usize), ValueError> {
        if buffer.len() < 4 {
            return Err(ValueError::InvalidBufferLength);
        }
        let period_ms = u32::from_le_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
        if period_ms == 0 {
            let (val, size) = StaticPositionValue::decode(&buffer[4..])?;
            Ok((PositionValue::Static(val), 4 + size))
        } else {
            if buffer.len() < 10 {
                return Err(ValueError::InvalidBufferLength);
            }
            let offset_ms = u32::from_le_bytes([buffer[4], buffer[5], buffer[6], buffer[7]]);
            let count = u16::from_le_bytes([buffer[8], buffer[9]]) as usize;
            if count == 0 {
                return Err(ValueError::ValidationErr("Dynamic value must have at least one keyframe"));
            }

            let mut cursor = 10;
            let mut keyframes = Vec::with_capacity(count);
            let mut segments = Vec::with_capacity(if count > 0 { count - 1 } else { 0 });

            for i in 0..count {
                if buffer.len() < cursor + 8 { // time(4) + pos(4)
                    return Err(ValueError::InvalidBufferLength);
                }
                let time_ms = u32::from_le_bytes([buffer[cursor], buffer[cursor+1], buffer[cursor+2], buffer[cursor+3]]);
                let x = i16::from_le_bytes([buffer[cursor+4], buffer[cursor+5]]);
                let y = i16::from_le_bytes([buffer[cursor+6], buffer[cursor+7]]);
                keyframes.push(Keyframe { time_ms, value: Position::new(x, y) });
                cursor += 8;

                if i < count - 1 {
                    if buffer.len() < cursor + 1 {
                        return Err(ValueError::InvalidBufferLength);
                    }
                    segments.push(PositionSegment::decode(buffer[cursor]));
                    cursor += 1;
                }
            }

            let val = TimeBasedPositionValue {
                period_ms,
                offset_ms,
                keyframes,
                segments,
            };
            val.validate()?;
            Ok((PositionValue::Dynamic(val), cursor))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AngleValue {
    Static(StaticAngleValue),
    Dynamic(TimeBasedAngleValue),
}

impl AngleValue {
    pub fn new_static(value: u8) -> Self {
        AngleValue::Static(StaticAngleValue::new(Angle::new(value)))
    }

    pub fn evaluate(&self, timestamp_ms: u64) -> Angle {
        match self {
            AngleValue::Static(s) => s.angle,
            AngleValue::Dynamic(d) => d.evaluate(timestamp_ms),
        }
    }

    pub fn decode(buffer: &[u8]) -> Result<(Self, usize), ValueError> {
        if buffer.len() < 4 {
            return Err(ValueError::InvalidBufferLength);
        }
        let period_ms = u32::from_le_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
        if period_ms == 0 {
            let (val, size) = StaticAngleValue::decode(&buffer[4..])?;
            Ok((AngleValue::Static(val), 4 + size))
        } else {
            if buffer.len() < 10 {
                return Err(ValueError::InvalidBufferLength);
            }
            let offset_ms = u32::from_le_bytes([buffer[4], buffer[5], buffer[6], buffer[7]]);
            let count = u16::from_le_bytes([buffer[8], buffer[9]]) as usize;
            if count == 0 {
                return Err(ValueError::ValidationErr("Dynamic value must have at least one keyframe"));
            }

            let mut cursor = 10;
            let mut keyframes = Vec::with_capacity(count);
            let mut segments = Vec::with_capacity(if count > 0 { count - 1 } else { 0 });

            for i in 0..count {
                if buffer.len() < cursor + 5 { // time(4) + angle(1)
                    return Err(ValueError::InvalidBufferLength);
                }
                let time_ms = u32::from_le_bytes([buffer[cursor], buffer[cursor+1], buffer[cursor+2], buffer[cursor+3]]);
                let val = buffer[cursor+4];
                keyframes.push(Keyframe { time_ms, value: Angle::new(val) });
                cursor += 5;

                if i < count - 1 {
                    if buffer.len() < cursor + 1 {
                        return Err(ValueError::InvalidBufferLength);
                    }
                    segments.push(AngleSegment::decode(buffer[cursor]));
                    cursor += 1;
                }
            }

            let val = TimeBasedAngleValue {
                period_ms,
                offset_ms,
                keyframes,
                segments,
            };
            val.validate()?;
            Ok((AngleValue::Dynamic(val), cursor))
        }
    }
}
