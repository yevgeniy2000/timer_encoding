use super::error::ValueError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: i16,
    pub y: i16,
}

impl Position {
    pub const fn new(x: i16, y: i16) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticPositionValue {
    pub position: Position,
}

impl StaticPositionValue {
    pub const fn new(position: Position) -> Self {
        Self { position }
    }

    pub fn decode(buffer: &[u8]) -> Result<(Self, usize), ValueError> {
        if buffer.len() < 4 {
            return Err(ValueError::InvalidBufferLength);
        }
        let x = i16::from_le_bytes([buffer[0], buffer[1]]);
        let y = i16::from_le_bytes([buffer[2], buffer[3]]);
        Ok((Self { position: Position::new(x, y) }, 4))
    }
}
