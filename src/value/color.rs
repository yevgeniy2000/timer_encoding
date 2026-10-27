use super::error::ValueError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticColorValue {
    pub color: Color,
}

impl StaticColorValue {
    pub const fn new(color: Color) -> Self {
        Self { color }
    }

    pub fn decode(buffer: &[u8]) -> Result<(Self, usize), ValueError> {
        if buffer.len() < 3 {
            return Err(ValueError::InvalidBufferLength);
        }
        let color = Color::new(buffer[0], buffer[1], buffer[2]);
        Ok((Self { color }, 3))
    }
}
