use alloc::vec::Vec;
use crate::textures::error::TexturesError;
use crate::value::{ColorValue, PositionValue, AngleValue};
use alloc::string::String;
use alloc::vec;
#[cfg(feature = "embedded-graphics")]
use u8g2_fonts::FontRenderer;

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
    pub font_height: u8,
    pub text_id: Vec<u8>,
}

#[cfg(feature = "embedded-graphics")]
impl TextShape {
    pub fn get_font(&self) -> FontRenderer {
        crate::fonts::titillium::get_titillium_font(self.font_height)
    }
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
    fn decode(buffer: &[u8], kind: u8, text_id_size: usize, text_count: u32) -> Result<(Self, usize), TexturesError> {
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

                if cursor >= buffer.len() {
                    return Err(TexturesError::TruncatedInput);
                }
                let font_height = buffer[cursor];
                cursor += 1;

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
                let text_id_bytes = &buffer[cursor..cursor + text_id_size];
                let text_id_val = if text_id_size == 1 {
                    text_id_bytes[0] as u32
                } else if text_id_size == 2 {
                    u16::from_le_bytes([text_id_bytes[0], text_id_bytes[1]]) as u32
                } else if text_id_size == 4 {
                    u32::from_le_bytes([text_id_bytes[0], text_id_bytes[1], text_id_bytes[2], text_id_bytes[3]])
                } else {
                    return Err(TexturesError::InvalidLength);
                };

                if text_id_val >= text_count {
                    return Err(TexturesError::InvalidTextId);
                }

                let text_id = text_id_bytes.to_vec();
                cursor += text_id_size;

                Ok((Shape::Text(TextShape {
                    position,
                    vertical_anchor,
                    horizontal_anchor,
                    font_id,
                    font_height,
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
    fn decode(buffer: &[u8], text_id_size: usize, current_texture_id: u16, text_count: u32) -> Result<(Self, usize), TexturesError> {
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
                let (shape, size) = Shape::decode(&buffer[cursor..], shape_kind, text_id_size, text_count)?;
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
    pub fn decode(buffer: &[u8], text_id_size: usize, current_texture_id: u16, text_count: u32) -> Result<(Self, usize), TexturesError> {
        if buffer.len() < 2 {
            return Err(TexturesError::TruncatedInput);
        }
        let element_count = u16::from_le_bytes([buffer[0], buffer[1]]) as usize;
        let mut cursor = 2;
        let mut elements = Vec::with_capacity(element_count);
        for _ in 0..element_count {
            let (element, size) = CanvasElement::decode(&buffer[cursor..], text_id_size, current_texture_id, text_count)?;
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
    pub fn decode(buffer: &[u8], text_id_size: usize, current_texture_id: u16, text_count: u32) -> Result<(Self, usize), TexturesError> {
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
                let (canvas, size) = Canvas::decode(&buffer[cursor..], text_id_size, current_texture_id, text_count)?;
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
    pub fn decode(buffer: &[u8], text_id_size: usize, text_count: u32) -> Result<(Self, usize), TexturesError> {
        if buffer.len() < 2 {
            return Err(TexturesError::TruncatedInput);
        }
        let texture_count = u16::from_le_bytes([buffer[0], buffer[1]]) as usize;
        let mut cursor = 2;
        let mut textures = Vec::with_capacity(texture_count);
        for i in 0..texture_count {
            let (texture, size) = Texture::decode(&buffer[cursor..], text_id_size, i as u16, text_count)?;
            cursor += size;
            textures.push(texture);
        }
        Ok((TexturesTable { textures }, cursor))
    }
}

/// A flattened, evaluated version of a canvas for a specific timestamp.
#[derive(Debug, Clone, PartialEq)]
pub struct EvaluatedCanvas {
    pub elements: Vec<EvaluatedElement>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EvaluatedElement {
    Shape {
        shape: EvaluatedShape,
        texture: EvaluatedTexture,
    },
    Icon(IconId),
}

#[derive(Debug, Clone, PartialEq)]
pub enum EvaluatedShape {
    Text {
        position: crate::value::Position,
        vertical_anchor: VerticalAnchor,
        horizontal_anchor: HorizontalAnchor,
        font_id: u8,
        font_height: u8,
        text: String,
    },
    Rect {
        from: crate::value::Position,
        to: crate::value::Position,
    },
    Line {
        from: crate::value::Position,
        to: crate::value::Position,
        thickness: u8,
    },
    Circle {
        center: crate::value::Position,
        radius_from: u8,
        radius_to: u8,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum EvaluatedTexture {
    Color(crate::value::Color),
    Gradient(EvaluatedGradient),
}

#[derive(Debug, Clone, PartialEq)]
pub enum EvaluatedGradient {
    Linear {
        direction: crate::value::Angle,
        stops: Vec<EvaluatedGradientStop>,
    },
    TwoDimensional {
        stops: Vec<EvaluatedGradientStop>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct EvaluatedGradientStop {
    pub position: u8,
    pub color: crate::value::Color,
}

impl Texture {
    pub fn evaluate<P: crate::timed_strings::TimerProvider>(
        &self,
        timestamp_ms: u64,
        table: &TexturesTable,
        strings: &crate::timed_strings::TimedStrings,
        provider: &P,
        depth: usize,
    ) -> Vec<EvaluatedElement> {
        if depth > 16 {
            return Vec::new();
        }

        match self {
            Texture::Color(cv) => {
                vec![EvaluatedElement::Shape {
                    shape: EvaluatedShape::Rect {
                        from: crate::value::Position::new(0, 0),
                        to: crate::value::Position::new(32767, 32767),
                    },
                    texture: EvaluatedTexture::Color(cv.evaluate(timestamp_ms)),
                }]
            }
            Texture::Gradient(g) => {
                vec![EvaluatedElement::Shape {
                    shape: EvaluatedShape::Rect {
                        from: crate::value::Position::new(0, 0),
                        to: crate::value::Position::new(32767, 32767),
                    },
                    texture: EvaluatedTexture::Gradient(g.evaluate(timestamp_ms)),
                }]
            }
            Texture::Canvas(c) => c.evaluate(timestamp_ms, table, strings, provider, depth + 1),
        }
    }
}

impl Gradient {
    pub fn evaluate(&self, timestamp_ms: u64) -> EvaluatedGradient {
        match self {
            Gradient::Linear(lg) => EvaluatedGradient::Linear {
                direction: lg.direction.evaluate(timestamp_ms),
                stops: lg.stops.iter().map(|s| EvaluatedGradientStop {
                    position: s.position,
                    color: s.color.evaluate(timestamp_ms),
                }).collect(),
            },
            Gradient::TwoDimensional(tg) => EvaluatedGradient::TwoDimensional {
                stops: tg.points.iter().map(|s| EvaluatedGradientStop {
                    position: 0, // 2D points don't have a single linear position
                    color: s.color.evaluate(timestamp_ms),
                }).collect(),
            },
        }
    }
}

impl Canvas {
    pub fn evaluate<P: crate::timed_strings::TimerProvider>(
        &self,
        timestamp_ms: u64,
        table: &TexturesTable,
        strings: &crate::timed_strings::TimedStrings,
        provider: &P,
        depth: usize,
    ) -> Vec<EvaluatedElement> {
        let mut evaluated = Vec::new();
        for element in &self.elements {
            match element {
                CanvasElement::Icon(icon) => {
                    evaluated.push(EvaluatedElement::Icon(*icon));
                }
                CanvasElement::TexturedShape(ts) => {
                    let texture = match table.textures.get(ts.texture_id as usize) {
                        Some(t) => t,
                        None => continue,
                    };

                    match texture {
                        Texture::Color(cv) => {
                            evaluated.push(EvaluatedElement::Shape {
                                shape: ts.shape.evaluate(timestamp_ms, strings, provider),
                                texture: EvaluatedTexture::Color(cv.evaluate(timestamp_ms)),
                            });
                        }
                        Texture::Gradient(g) => {
                            evaluated.push(EvaluatedElement::Shape {
                                shape: ts.shape.evaluate(timestamp_ms, strings, provider),
                                texture: EvaluatedTexture::Gradient(g.evaluate(timestamp_ms)),
                            });
                        }
                        Texture::Canvas(c) => {
                            evaluated.extend(c.evaluate(timestamp_ms, table, strings, provider, depth + 1));
                        }
                    }
                }
            }
        }
        evaluated
    }
}

impl Shape {
    pub fn evaluate<P: crate::timed_strings::TimerProvider>(
        &self,
        timestamp_ms: u64,
        strings: &crate::timed_strings::TimedStrings,
        provider: &P,
    ) -> EvaluatedShape {
        match self {
            Shape::Text(ts) => {
                let mut text = String::new();
                for &sid in &ts.text_id {
                    let _ = strings.resolve_into(sid as u16, timestamp_ms as i64, provider, &mut text);
                }
                EvaluatedShape::Text {
                    position: ts.position.evaluate(timestamp_ms),
                    vertical_anchor: ts.vertical_anchor,
                    horizontal_anchor: ts.horizontal_anchor,
                    font_id: ts.font_id,
                    font_height: ts.font_height,
                    text,
                }
            }
            Shape::Rect(rs) => EvaluatedShape::Rect {
                from: rs.from.evaluate(timestamp_ms),
                to: rs.to.evaluate(timestamp_ms),
            },
            Shape::Line(ls) => EvaluatedShape::Line {
                from: ls.from.evaluate(timestamp_ms),
                to: ls.to.evaluate(timestamp_ms),
                thickness: ls.thickness,
            },
            Shape::Circle(cs) => EvaluatedShape::Circle {
                center: cs.center.evaluate(timestamp_ms),
                radius_from: cs.radius_from,
                radius_to: cs.radius_to,
            },
        }
    }
}

impl EvaluatedCanvas {
    pub fn to_flat_buffer(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(&(self.elements.len() as u32).to_le_bytes());
        for el in &self.elements {
            el.encode_into(&mut buf);
        }
        buf
    }
}

impl EvaluatedElement {
    fn encode_into(&self, buf: &mut Vec<u8>) {
        match self {
            EvaluatedElement::Shape { shape, texture } => {
                buf.push(0); // Discriminant for Shape
                shape.encode_into(buf);
                texture.encode_into(buf);
            }
            EvaluatedElement::Icon(icon) => {
                buf.push(1); // Discriminant for Icon
                let id: u16 = match icon {
                    IconId::WeatherSun => 0x0000,
                    IconId::WeatherRain => 0x0001,
                    IconId::WeatherCloudy => 0x0002,
                    IconId::WeatherSnow => 0x0003,
                    IconId::Bicycle => 0x0100,
                    IconId::Car => 0x0101,
                    IconId::Pedestrian => 0x0102,
                    IconId::Motorcycle => 0x0103,
                    IconId::Unknown(id) => *id,
                };
                buf.extend_from_slice(&id.to_le_bytes());
            }
        }
    }
}

impl EvaluatedShape {
    fn encode_into(&self, buf: &mut Vec<u8>) {
        match self {
            EvaluatedShape::Text { position, vertical_anchor, horizontal_anchor, font_id, font_height, text } => {
                buf.push(0);
                buf.extend_from_slice(&position.x.to_le_bytes());
                buf.extend_from_slice(&position.y.to_le_bytes());
                buf.push(*vertical_anchor as u8);
                buf.push(*horizontal_anchor as u8);
                buf.push(*font_id);
                buf.push(*font_height);
                let bytes = text.as_bytes();
                buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
                buf.extend_from_slice(bytes);
            }
            EvaluatedShape::Rect { from, to } => {
                buf.push(1);
                buf.extend_from_slice(&from.x.to_le_bytes());
                buf.extend_from_slice(&from.y.to_le_bytes());
                buf.extend_from_slice(&to.x.to_le_bytes());
                buf.extend_from_slice(&to.y.to_le_bytes());
            }
            EvaluatedShape::Line { from, to, thickness } => {
                buf.push(2);
                buf.extend_from_slice(&from.x.to_le_bytes());
                buf.extend_from_slice(&from.y.to_le_bytes());
                buf.extend_from_slice(&to.x.to_le_bytes());
                buf.extend_from_slice(&to.y.to_le_bytes());
                buf.push(*thickness);
            }
            EvaluatedShape::Circle { center, radius_from, radius_to } => {
                buf.push(3);
                buf.extend_from_slice(&center.x.to_le_bytes());
                buf.extend_from_slice(&center.y.to_le_bytes());
                buf.push(*radius_from);
                buf.push(*radius_to);
            }
        }
    }
}

impl EvaluatedTexture {
    fn encode_into(&self, buf: &mut Vec<u8>) {
        match self {
            EvaluatedTexture::Color(c) => {
                buf.push(0);
                buf.push(c.r);
                buf.push(c.g);
                buf.push(c.b);
            }
            EvaluatedTexture::Gradient(g) => {
                buf.push(1);
                g.encode_into(buf);
            }
        }
    }
}

impl EvaluatedGradient {
    fn encode_into(&self, buf: &mut Vec<u8>) {
        match self {
            EvaluatedGradient::Linear { direction, stops } => {
                buf.push(0);
                buf.push(direction.value);
                buf.extend_from_slice(&(stops.len() as u32).to_le_bytes());
                for stop in stops {
                    buf.push(stop.position);
                    buf.push(stop.color.r);
                    buf.push(stop.color.g);
                    buf.push(stop.color.b);
                }
            }
            EvaluatedGradient::TwoDimensional { stops } => {
                buf.push(1);
                buf.extend_from_slice(&(stops.len() as u32).to_le_bytes());
                for stop in stops {
                    buf.push(stop.position);
                    buf.push(stop.color.r);
                    buf.push(stop.color.g);
                    buf.push(stop.color.b);
                }
            }
        }
    }
}
