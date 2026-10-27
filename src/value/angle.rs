use super::error::ValueError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Angle {
    pub value: u8,
}

impl Angle {
    pub const fn new(value: u8) -> Self {
        Self { value }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticAngleValue {
    pub angle: Angle,
}

impl StaticAngleValue {
    pub const fn new(angle: Angle) -> Self {
        Self { angle }
    }

    pub fn decode(buffer: &[u8]) -> Result<(Self, usize), ValueError> {
        if buffer.is_empty() {
            return Err(ValueError::InvalidBufferLength);
        }
        Ok((Self { angle: Angle::new(buffer[0]) }, 1))
    }
}
