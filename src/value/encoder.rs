use super::color::StaticColorValue;
use super::position::StaticPositionValue;
use super::angle::StaticAngleValue;
use super::time_based::{ColorSegment, PositionSegment, AngleSegment};
use super::decoding::{ColorValue, PositionValue, AngleValue};
use super::error::ValueError;
use super::interpolation::{TimingFunction, ColorInterpolationSpace};

pub trait ValueEncoder {
    fn encode(&self, buffer: &mut [u8]) -> Result<usize, ValueError>;
}

impl PositionSegment {
    pub fn encode(&self) -> u8 {
        let timing_bits = match self.timing {
            TimingFunction::Linear => 0,
            TimingFunction::EaseIn => 1,
            TimingFunction::EaseOut => 2,
            TimingFunction::EaseInOut => 3,
            TimingFunction::Step => 4,
        };
        timing_bits & 0x07
    }
}

impl ColorSegment {
    pub fn encode(&self) -> u8 {
        let timing_bits = match self.timing {
            TimingFunction::Linear => 0,
            TimingFunction::EaseIn => 1,
            TimingFunction::EaseOut => 2,
            TimingFunction::EaseInOut => 3,
            TimingFunction::Step => 4,
        };
        let space_bits = match self.color_space {
            ColorInterpolationSpace::Rgb => 0,
            ColorInterpolationSpace::Hsl => 1,
            ColorInterpolationSpace::Lab => 2,
        };
        (timing_bits & 0x07) | ((space_bits & 0x03) << 3)
    }
}

impl AngleSegment {
    pub fn encode(&self) -> u8 {
        let timing_bits = match self.timing {
            TimingFunction::Linear => 0,
            TimingFunction::EaseIn => 1,
            TimingFunction::EaseOut => 2,
            TimingFunction::EaseInOut => 3,
            TimingFunction::Step => 4,
        };
        let direction_bit = if self.clockwise { 1 } else { 0 };
        (timing_bits & 0x07) | ((direction_bit & 0x01) << 3)
    }
}

impl ValueEncoder for StaticColorValue {
    fn encode(&self, buffer: &mut [u8]) -> Result<usize, ValueError> {
        if buffer.len() < 3 {
            return Err(ValueError::InvalidBufferLength);
        }
        buffer[0] = self.color.r;
        buffer[1] = self.color.g;
        buffer[2] = self.color.b;
        Ok(3)
    }
}

impl ValueEncoder for StaticPositionValue {
    fn encode(&self, buffer: &mut [u8]) -> Result<usize, ValueError> {
        if buffer.len() < 4 {
            return Err(ValueError::InvalidBufferLength);
        }
        let x_bytes = self.position.x.to_le_bytes();
        let y_bytes = self.position.y.to_le_bytes();
        buffer[0..2].copy_from_slice(&x_bytes);
        buffer[2..4].copy_from_slice(&y_bytes);
        Ok(4)
    }
}

impl ValueEncoder for StaticAngleValue {
    fn encode(&self, buffer: &mut [u8]) -> Result<usize, ValueError> {
        if buffer.is_empty() {
            return Err(ValueError::InvalidBufferLength);
        }
        buffer[0] = self.angle.value;
        Ok(1)
    }
}

impl ColorValue {
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, ValueError> {
        match self {
            ColorValue::Static(s) => {
                if buffer.len() < 7 {
                    return Err(ValueError::InvalidBufferLength);
                }
                buffer[0..4].copy_from_slice(&0u32.to_le_bytes());
                let size = s.encode(&mut buffer[4..])?;
                Ok(4 + size)
            }
            ColorValue::Dynamic(d) => {
                let mut cursor = 0;
                if buffer.len() < 10 {
                    return Err(ValueError::InvalidBufferLength);
                }
                buffer[cursor..cursor+4].copy_from_slice(&d.period_ms.to_le_bytes());
                cursor += 4;
                buffer[cursor..cursor+4].copy_from_slice(&d.offset_ms.to_le_bytes());
                cursor += 4;
                buffer[cursor..cursor+2].copy_from_slice(&(d.keyframes.len() as u16).to_le_bytes());
                cursor += 2;

                for i in 0..d.keyframes.len() {
                    if buffer.len() < cursor + 7 {
                        return Err(ValueError::InvalidBufferLength);
                    }
                    let k = &d.keyframes[i];
                    buffer[cursor..cursor+4].copy_from_slice(&k.time_ms.to_le_bytes());
                    buffer[cursor+4] = k.value.r;
                    buffer[cursor+5] = k.value.g;
                    buffer[cursor+6] = k.value.b;
                    cursor += 7;

                    if i < d.keyframes.len() - 1 {
                        if buffer.len() < cursor + 1 {
                            return Err(ValueError::InvalidBufferLength);
                        }
                        buffer[cursor] = d.segments[i].encode();
                        cursor += 1;
                    }
                }
                Ok(cursor)
            }
        }
    }
}

impl PositionValue {
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, ValueError> {
        match self {
            PositionValue::Static(s) => {
                if buffer.len() < 8 {
                    return Err(ValueError::InvalidBufferLength);
                }
                buffer[0..4].copy_from_slice(&0u32.to_le_bytes());
                let size = s.encode(&mut buffer[4..])?;
                Ok(4 + size)
            }
            PositionValue::Dynamic(d) => {
                let mut cursor = 0;
                if buffer.len() < 10 {
                    return Err(ValueError::InvalidBufferLength);
                }
                buffer[cursor..cursor+4].copy_from_slice(&d.period_ms.to_le_bytes());
                cursor += 4;
                buffer[cursor..cursor+4].copy_from_slice(&d.offset_ms.to_le_bytes());
                cursor += 4;
                buffer[cursor..cursor+2].copy_from_slice(&(d.keyframes.len() as u16).to_le_bytes());
                cursor += 2;

                for i in 0..d.keyframes.len() {
                    if buffer.len() < cursor + 8 {
                        return Err(ValueError::InvalidBufferLength);
                    }
                    let k = &d.keyframes[i];
                    buffer[cursor..cursor+4].copy_from_slice(&k.time_ms.to_le_bytes());
                    let x_bytes = k.value.x.to_le_bytes();
                    let y_bytes = k.value.y.to_le_bytes();
                    buffer[cursor+4..cursor+6].copy_from_slice(&x_bytes);
                    buffer[cursor+6..cursor+8].copy_from_slice(&y_bytes);
                    cursor += 8;

                    if i < d.keyframes.len() - 1 {
                        if buffer.len() < cursor + 1 {
                            return Err(ValueError::InvalidBufferLength);
                        }
                        buffer[cursor] = d.segments[i].encode();
                        cursor += 1;
                    }
                }
                Ok(cursor)
            }
        }
    }
}

impl AngleValue {
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, ValueError> {
        match self {
            AngleValue::Static(s) => {
                if buffer.len() < 5 {
                    return Err(ValueError::InvalidBufferLength);
                }
                buffer[0..4].copy_from_slice(&0u32.to_le_bytes());
                let size = s.encode(&mut buffer[4..])?;
                Ok(4 + size)
            }
            AngleValue::Dynamic(d) => {
                let mut cursor = 0;
                if buffer.len() < 10 {
                    return Err(ValueError::InvalidBufferLength);
                }
                buffer[cursor..cursor+4].copy_from_slice(&d.period_ms.to_le_bytes());
                cursor += 4;
                buffer[cursor..cursor+4].copy_from_slice(&d.offset_ms.to_le_bytes());
                cursor += 4;
                buffer[cursor..cursor+2].copy_from_slice(&(d.keyframes.len() as u16).to_le_bytes());
                cursor += 2;

                for i in 0..d.keyframes.len() {
                    if buffer.len() < cursor + 5 {
                        return Err(ValueError::InvalidBufferLength);
                    }
                    let k = &d.keyframes[i];
                    buffer[cursor..cursor+4].copy_from_slice(&k.time_ms.to_le_bytes());
                    buffer[cursor+4] = k.value.value;
                    cursor += 5;

                    if i < d.keyframes.len() - 1 {
                        if buffer.len() < cursor + 1 {
                            return Err(ValueError::InvalidBufferLength);
                        }
                        buffer[cursor] = d.segments[i].encode();
                        cursor += 1;
                    }
                }
                Ok(cursor)
            }
        }
    }
}
