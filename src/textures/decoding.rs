use alloc::vec::Vec;
use crate::value::{ColorValue, PositionValue, AngleValue};
use crate::textures::error::TexturesError;

/// Vertical anchor position for text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerticalAnchor {
    /// Align text to the top.
    Top = 0,
    /// Align text to the middle.
    Middle = 1,
    /// Align text to the bottom.
    Bottom = 2,
}

/// Horizontal anchor position for text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HorizontalAnchor {
    /// Align text to the left.
    Left = 0,
    /// Align text to the center.
    Center = 1,
    /// Align text to the right.
    Right = 2,
}

/// A text shape element with position, anchor, font, and text identifier.
#[derive(Debug, Clone, PartialEq)]
pub struct TextShape {
    pub position: PositionValue,
    pub vertical_anchor: VerticalAnchor,
    pub horizontal_anchor: HorizontalAnchor,
    pub font_id: u8,
    pub text_id: Vec<u8>,
}

/// A rectangular shape defined by two corner points.
#[derive(Debug, Clone, PartialEq)]
pub struct RectShape {
    pub from: PositionValue,
    pub to: PositionValue,
}

/// A line shape defined by start and end points and a thickness.
#[derive(Debug, Clone, PartialEq)]
pub struct LineShape {
    pub from: PositionValue,
    pub to: PositionValue,
    pub thickness: u8,
}

/// A circle shape defined by a center point and inner/outer radii.
#[derive(Debug, Clone, PartialEq)]
pub struct CircleShape {
    pub center: PositionValue,
    pub radius_from: u8,
    pub radius_to: u8,
}

/// Represents any shape that can be drawn on a canvas.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Text(TextShape),
    Rect(RectShape),
    Line(LineShape),
    Circle(CircleShape),
}

/// Predefined icon identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconId {
    WeatherSun,
    WeatherRain,
    WeatherCloudy,
    WeatherSnow,
    // Add more as needed or use a generic variant for unknown
    Bicycle,
    Car,
    Pedestrian,
    Motorcycle,
    /// An unknown icon ID that should not be rendered.
    Unknown(u16),
}

impl From<u16> for IconId {
    fn from(id: u16) -> Self {
        match id {
            0x0000 => IconId::WeatherSun,
            0x0001 => IconId::WeatherRain,
            0x0002 => IconId::WeatherCloudy,
            0x0003 => IconId::WeatherSnow,
            0x0100 => IconId::Bicycle,
            0x0101 => IconId::Car,
            0x0102 => IconId::Pedestrian,
            0x0103 => IconId::Motorcycle,
            _ => IconId::Unknown(id),
        }
    }
}

/// A shape associated with a texture reference.
#[derive(Debug, Clone, PartialEq)]
pub struct TexturedShape {
    pub shape: Shape,
    /// Reference to a texture in the global `TexturesTable`.
    pub texture_id: u16,
}

/// An element that can be placed on a canvas.
#[derive(Debug, Clone, PartialEq)]
pub enum CanvasElement {
    TexturedShape(TexturedShape),
    Icon(IconId),
}

/// A collection of canvas elements.
#[derive(Debug, Clone, PartialEq)]
pub struct Canvas {
    pub elements: Vec<CanvasElement>,
}

/// A stop in a linear gradient, defining a position and color.
#[derive(Debug, Clone, PartialEq)]
pub struct GradientStop {
    /// Normalized position (0-255).
    pub position: u8,
    pub color: ColorValue,
}

/// A linear gradient definition.
#[derive(Debug, Clone, PartialEq)]
pub struct LinearGradient {
    pub direction: AngleValue,
    pub stops: Vec<GradientStop>,
}

/// A point in a 2D gradient, defining a position and color.
#[derive(Debug, Clone, PartialEq)]
pub struct GradientPoint {
    pub position: PositionValue,
    pub color: ColorValue,
}

/// A 2D point gradient definition using Inverse-Distance-Weighting interpolation.
#[derive(Debug, Clone, PartialEq)]
pub struct TwoDimensionalGradient {
    pub points: Vec<GradientPoint>,
}

/// Represents a gradient texture.
#[derive(Debug, Clone, PartialEq)]
pub enum Gradient {
    Linear(LinearGradient),
    TwoDimensional(TwoDimensionalGradient),
}

/// A texture that can be applied to shapes.
#[derive(Debug, Clone, PartialEq)]
pub enum Texture {
    Color(ColorValue),
    Gradient(Gradient),
    Canvas(Canvas),
}

/// The global table of textures, indexed by `texture_id`.
#[derive(Debug, Clone, PartialEq)]
pub struct TexturesTable {
    pub textures: Vec<Texture>,
}

impl Shape {
    /// Decodes a shape from the given buffer based on the provided discriminant `kind`.
    fn decode(buffer: &[u8], kind: u8, text_id_size: usize) -> Result<(Self, usize), TexturesError> {
        match kind {
            0x00 => {
                let mut cursor = 0;
                let (position, size) = PositionValue::decode(&buffer[cursor..])?;
                cursor += size;
                if cursor >= buffer.len() {
                    return Err(TexturesError::TruncatedInput);
                }
                let anchor_and_font = buffer[cursor];
                cursor += 1;
                
                let v_anchor = (anchor_and_font >> 6) & 0x03;
                let h_anchor = (anchor_and_font >> 4) & 0x03;
                let font_id = anchor_and_font & 0x0F;

                let vertical_anchor = match v_anchor {
                    0 => VerticalAnchor::Top,
                    1 => VerticalAnchor::Middle,
                    2 => VerticalAnchor::Bottom,
                    _ => return Err(TexturesError::InvalidAnchor),
                };

                let horizontal_anchor = match h_anchor {
                    0 => HorizontalAnchor::Left,
                    1 => HorizontalAnchor::Center,
                    2 => HorizontalAnchor::Right,
                    _ => return Err(TexturesError::InvalidAnchor),
                };

                if cursor + text_id_size > buffer.len() {
                    return Err(TexturesError::TruncatedInput);
                }
                let text_id = buffer[cursor..cursor + text_id_size].to_vec();
                cursor += text_id_size;

                Ok((Shape::Text(TextShape {
                    position,
                    vertical_anchor,
                    horizontal_anchor,
                    font_id,
                    text_id,
                }), cursor))
            }
            0x01 => {
                let mut cursor = 0;
                let (from, size) = PositionValue::decode(&buffer[cursor..])?;
                cursor += size;
                let (to, size) = PositionValue::decode(&buffer[cursor..])?;
                cursor += size;
                Ok((Shape::Rect(RectShape { from, to }), cursor))
            }
            0x02 => {
                let mut cursor = 0;
                let (from, size) = PositionValue::decode(&buffer[cursor..])?;
                cursor += size;
                let (to, size) = PositionValue::decode(&buffer[cursor..])?;
                cursor += size;
                if cursor >= buffer.len() {
                    return Err(TexturesError::TruncatedInput);
                }
                let thickness = buffer[cursor];
                cursor += 1;
                Ok((Shape::Line(LineShape { from, to, thickness }), cursor))
            }
            0x03 => {
                let mut cursor = 0;
                let (center, size) = PositionValue::decode(&buffer[cursor..])?;
                cursor += size;
                if cursor + 2 > buffer.len() {
                    return Err(TexturesError::TruncatedInput);
                }
                let radius_from = buffer[cursor];
                let radius_to = buffer[cursor + 1];
                cursor += 2;
                Ok((Shape::Circle(CircleShape { center, radius_from, radius_to }), cursor))
            }
            _ => Err(TexturesError::InvalidDiscriminant),
        }
    }
}

impl CanvasElement {
    /// Decodes a canvas element from the given buffer.
    ///
    /// Validates texture references against `current_texture_id` to ensure no forward references or cycles.
    fn decode(buffer: &[u8], text_id_size: usize, current_texture_id: u16) -> Result<(Self, usize), TexturesError> {
        if buffer.is_empty() {
            return Err(TexturesError::TruncatedInput);
        }
        let kind = buffer[0];
        let mut cursor = 1;
        match kind {
            0x00 => {
                if cursor >= buffer.len() {
                    return Err(TexturesError::TruncatedInput);
                }
                let shape_kind = buffer[cursor];
                cursor += 1;
                let (shape, size) = Shape::decode(&buffer[cursor..], shape_kind, text_id_size)?;
                cursor += size;
                if cursor + 2 > buffer.len() {
                    return Err(TexturesError::TruncatedInput);
                }
                let texture_id = u16::from_le_bytes([buffer[cursor], buffer[cursor + 1]]);
                cursor += 2;
                
                if texture_id >= current_texture_id {
                    return Err(TexturesError::InvalidReference);
                }

                Ok((CanvasElement::TexturedShape(TexturedShape { shape, texture_id }), cursor))
            }
            0x01 => {
                if cursor + 2 > buffer.len() {
                    return Err(TexturesError::TruncatedInput);
                }
                let icon_id = u16::from_le_bytes([buffer[cursor], buffer[cursor + 1]]);
                cursor += 2;
                Ok((CanvasElement::Icon(IconId::from(icon_id)), cursor))
            }
            _ => Err(TexturesError::InvalidDiscriminant),
        }
    }
}

impl Canvas {
    /// Decodes a canvas payload containing multiple elements.
    pub fn decode(buffer: &[u8], text_id_size: usize, current_texture_id: u16) -> Result<(Self, usize), TexturesError> {
        if buffer.len() < 2 {
            return Err(TexturesError::TruncatedInput);
        }
        let element_count = u16::from_le_bytes([buffer[0], buffer[1]]) as usize;
        let mut cursor = 2;
        let mut elements = Vec::with_capacity(element_count);
        for _ in 0..element_count {
            let (element, size) = CanvasElement::decode(&buffer[cursor..], text_id_size, current_texture_id)?;
            cursor += size;
            elements.push(element);
        }
        Ok((Canvas { elements }, cursor))
    }
}

impl Gradient {
    /// Decodes a gradient texture payload.
    fn decode(buffer: &[u8]) -> Result<(Self, usize), TexturesError> {
        if buffer.is_empty() {
            return Err(TexturesError::TruncatedInput);
        }
        let kind = buffer[0];
        let mut cursor = 1;
        match kind {
            0x00 => {
                let (direction, size) = AngleValue::decode(&buffer[cursor..])?;
                cursor += size;
                if cursor >= buffer.len() {
                    return Err(TexturesError::TruncatedInput);
                }
                let stop_count = buffer[cursor] as usize;
                cursor += 1;
                if stop_count < 2 {
                    return Err(TexturesError::InvalidStopCount);
                }
                let mut stops = Vec::with_capacity(stop_count);
                let mut last_position = None;
                for _ in 0..stop_count {
                    if cursor >= buffer.len() {
                        return Err(TexturesError::TruncatedInput);
                    }
                    let position = buffer[cursor];
                    cursor += 1;
                    if let Some(last) = last_position {
                        if position <= last {
                            return Err(TexturesError::InvalidLength); // Or a more specific error
                        }
                    }
                    last_position = Some(position);
                    let (color, size) = ColorValue::decode(&buffer[cursor..])?;
                    cursor += size;
                    stops.push(GradientStop { position, color });
                }
                Ok((Gradient::Linear(LinearGradient { direction, stops }), cursor))
            }
            0x01 => {
                if cursor + 2 > buffer.len() {
                    return Err(TexturesError::TruncatedInput);
                }
                let point_count = u16::from_le_bytes([buffer[cursor], buffer[cursor + 1]]) as usize;
                cursor += 2;
                if point_count == 0 {
                    return Err(TexturesError::EmptyGradient);
                }
                let mut points = Vec::with_capacity(point_count);
                for _ in 0..point_count {
                    let (position, size) = PositionValue::decode(&buffer[cursor..])?;
                    cursor += size;
                    let (color, size) = ColorValue::decode(&buffer[cursor..])?;
                    cursor += size;
                    points.push(GradientPoint { position, color });
                }
                Ok((Gradient::TwoDimensional(TwoDimensionalGradient { points }), cursor))
            }
            _ => Err(TexturesError::InvalidDiscriminant),
        }
    }
}

impl Texture {
    /// Decodes a single texture record from the buffer.
    pub fn decode(buffer: &[u8], text_id_size: usize, current_texture_id: u16) -> Result<(Self, usize), TexturesError> {
        if buffer.is_empty() {
            return Err(TexturesError::TruncatedInput);
        }
        let kind = buffer[0];
        let mut cursor = 1;
        match kind {
            0x00 => {
                let (color, size) = ColorValue::decode(&buffer[cursor..])?;
                cursor += size;
                Ok((Texture::Color(color), cursor))
            }
            0x01 => {
                let (gradient, size) = Gradient::decode(&buffer[cursor..])?;
                cursor += size;
                Ok((Texture::Gradient(gradient), cursor))
            }
            0x02 => {
                let (canvas, size) = Canvas::decode(&buffer[cursor..], text_id_size, current_texture_id)?;
                cursor += size;
                Ok((Texture::Canvas(canvas), cursor))
            }
            _ => Err(TexturesError::InvalidDiscriminant),
        }
    }
}

impl TexturesTable {
    /// Decodes the entire texture table from the buffer.
    ///
    /// The table starts with a 2-byte `texture_count`, followed by that many texture records.
    pub fn decode(buffer: &[u8], text_id_size: usize) -> Result<(Self, usize), TexturesError> {
        if buffer.len() < 2 {
            return Err(TexturesError::TruncatedInput);
        }
        let texture_count = u16::from_le_bytes([buffer[0], buffer[1]]) as usize;
        let mut cursor = 2;
        let mut textures = Vec::with_capacity(texture_count);
        for i in 0..texture_count {
            let (texture, size) = Texture::decode(&buffer[cursor..], text_id_size, i as u16)?;
            cursor += size;
            textures.push(texture);
        }
        Ok((TexturesTable { textures }, cursor))
    }
}
