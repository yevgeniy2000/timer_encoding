use alloc::vec::Vec;
use crate::textures::decoding::*;
use crate::textures::error::TexturesError;

/// A handle to a texture in a `TextureCollector`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureHandle(u16);

impl TextureHandle {
    /// Returns the ID of the texture.
    pub fn id(&self) -> u16 {
        self.0
    }
}

/// A collector that manages textures and deduplicates them during encoding.
pub struct TextureCollector {
    textures: Vec<Texture>,
}

impl TextureCollector {
    /// Creates a new `TextureCollector`.
    pub fn new() -> Self {
        Self {
            textures: Vec::new(),
        }
    }

    /// Adds a texture to the collector and returns a handle to it.
    ///
    /// If an identical texture has already been added, the same handle is returned.
    pub fn add(&mut self, texture: Texture) -> TextureHandle {
        if let Some(pos) = self.textures.iter().position(|t| t == &texture) {
            TextureHandle(pos as u16)
        } else {
            let handle = TextureHandle(self.textures.len() as u16);
            self.textures.push(texture);
            handle
        }
    }

    /// Builds the texture table by encoding all collected textures into the provided buffer.
    ///
    /// Returns the number of bytes written to the buffer.
    pub fn build(self, buffer: &mut [u8], text_id_size: usize) -> Result<usize, TexturesError> {
        encode_textures_table(&self.textures, buffer, text_id_size)
    }
}

/// Encodes a list of textures into a texture table buffer.
pub fn encode_textures_table(textures: &[Texture], buffer: &mut [u8], text_id_size: usize) -> Result<usize, TexturesError> {
    let mut cursor = 0;
    if buffer.len() < 2 {
        return Err(TexturesError::TruncatedInput);
    }
    let texture_count = textures.len() as u16;
    buffer[0..2].copy_from_slice(&texture_count.to_le_bytes());
    cursor += 2;

    for texture in textures {
        let size = encode_texture(texture, &mut buffer[cursor..], text_id_size)?;
        cursor += size;
    }

    Ok(cursor)
}

/// Encodes a single texture into the buffer.
fn encode_texture(texture: &Texture, buffer: &mut [u8], text_id_size: usize) -> Result<usize, TexturesError> {
    if buffer.is_empty() {
        return Err(TexturesError::TruncatedInput);
    }
    match texture {
        Texture::Color(color) => {
            buffer[0] = 0x00;
            let size = color.encode(&mut buffer[1..])?;
            Ok(1 + size)
        }
        Texture::Gradient(gradient) => {
            buffer[0] = 0x01;
            let size = encode_gradient(gradient, &mut buffer[1..])?;
            Ok(1 + size)
        }
        Texture::Canvas(canvas) => {
            buffer[0] = 0x02;
            let size = encode_canvas(canvas, &mut buffer[1..], text_id_size)?;
            Ok(1 + size)
        }
    }
}

/// Encodes a gradient into the buffer.
fn encode_gradient(gradient: &Gradient, buffer: &mut [u8]) -> Result<usize, TexturesError> {
    if buffer.is_empty() {
        return Err(TexturesError::TruncatedInput);
    }
    match gradient {
        Gradient::Linear(linear) => {
            buffer[0] = 0x00;
            let mut cursor = 1;
            let size = linear.direction.encode(&mut buffer[cursor..])?;
            cursor += size;
            if cursor >= buffer.len() {
                return Err(TexturesError::TruncatedInput);
            }
            if linear.stops.len() < 2 {
                return Err(TexturesError::InvalidStopCount);
            }
            buffer[cursor] = linear.stops.len() as u8;
            cursor += 1;
            for stop in &linear.stops {
                if cursor >= buffer.len() {
                    return Err(TexturesError::TruncatedInput);
                }
                buffer[cursor] = stop.position;
                cursor += 1;
                let size = stop.color.encode(&mut buffer[cursor..])?;
                cursor += size;
            }
            Ok(cursor)
        }
        Gradient::TwoDimensional(two_d) => {
            buffer[0] = 0x01;
            let mut cursor = 1;
            if cursor + 2 > buffer.len() {
                return Err(TexturesError::TruncatedInput);
            }
            if two_d.points.is_empty() {
                return Err(TexturesError::EmptyGradient);
            }
            buffer[cursor..cursor + 2].copy_from_slice(&(two_d.points.len() as u16).to_le_bytes());
            cursor += 2;
            for point in &two_d.points {
                let size = point.position.encode(&mut buffer[cursor..])?;
                cursor += size;
                let size = point.color.encode(&mut buffer[cursor..])?;
                cursor += size;
            }
            Ok(cursor)
        }
    }
}

/// Encodes a canvas into the buffer.
pub fn encode_canvas(canvas: &Canvas, buffer: &mut [u8], text_id_size: usize) -> Result<usize, TexturesError> {
    if buffer.len() < 2 {
        return Err(TexturesError::TruncatedInput);
    }
    buffer[0..2].copy_from_slice(&(canvas.elements.len() as u16).to_le_bytes());
    let mut cursor = 2;
    for element in &canvas.elements {
        let size = encode_canvas_element(element, &mut buffer[cursor..], text_id_size)?;
        cursor += size;
    }
    Ok(cursor)
}

/// Encodes a canvas element into the buffer.
fn encode_canvas_element(element: &CanvasElement, buffer: &mut [u8], text_id_size: usize) -> Result<usize, TexturesError> {
    if buffer.is_empty() {
        return Err(TexturesError::TruncatedInput);
    }
    match element {
        CanvasElement::TexturedShape(ts) => {
            buffer[0] = 0x00;
            let mut cursor = 1;
            if cursor >= buffer.len() {
                return Err(TexturesError::TruncatedInput);
            }
            let shape_kind = match ts.shape {
                Shape::Text(_) => 0x00,
                Shape::Rect(_) => 0x01,
                Shape::Line(_) => 0x02,
                Shape::Circle(_) => 0x03,
            };
            buffer[cursor] = shape_kind;
            cursor += 1;
            let size = encode_shape(&ts.shape, &mut buffer[cursor..], text_id_size)?;
            cursor += size;
            if cursor + 2 > buffer.len() {
                return Err(TexturesError::TruncatedInput);
            }
            buffer[cursor..cursor + 2].copy_from_slice(&ts.texture_id.to_le_bytes());
            cursor += 2;
            Ok(cursor)
        }
        CanvasElement::Icon(icon_id) => {
            buffer[0] = 0x01;
            let mut cursor = 1;
            if cursor + 2 > buffer.len() {
                return Err(TexturesError::TruncatedInput);
            }
            let id = match icon_id {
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
            buffer[cursor..cursor + 2].copy_from_slice(&id.to_le_bytes());
            cursor += 2;
            Ok(cursor)
        }
    }
}

/// Encodes a shape into the buffer.
fn encode_shape(shape: &Shape, buffer: &mut [u8], text_id_size: usize) -> Result<usize, TexturesError> {
    match shape {
        Shape::Text(text) => {
            let mut cursor = 0;
            let size = text.position.encode(&mut buffer[cursor..])?;
            cursor += size;
            if cursor >= buffer.len() {
                return Err(TexturesError::TruncatedInput);
            }
            let anchor_and_font = ((text.vertical_anchor as u8) << 6) | ((text.horizontal_anchor as u8) << 4) | (text.font_id & 0x0F);
            buffer[cursor] = anchor_and_font;
            cursor += 1;
            if cursor >= buffer.len() {
                return Err(TexturesError::TruncatedInput);
            }
            buffer[cursor] = text.font_height;
            cursor += 1;
            if text.text_id.len() != text_id_size {
                return Err(TexturesError::InvalidLength);
            }
            if cursor + text_id_size > buffer.len() {
                return Err(TexturesError::TruncatedInput);
            }
            buffer[cursor..cursor + text_id_size].copy_from_slice(&text.text_id);
            cursor += text_id_size;
            Ok(cursor)
        }
        Shape::Rect(rect) => {
            let mut cursor = 0;
            let size = rect.from.encode(&mut buffer[cursor..])?;
            cursor += size;
            let size = rect.to.encode(&mut buffer[cursor..])?;
            cursor += size;
            Ok(cursor)
        }
        Shape::Line(line) => {
            let mut cursor = 0;
            let size = line.from.encode(&mut buffer[cursor..])?;
            cursor += size;
            let size = line.to.encode(&mut buffer[cursor..])?;
            cursor += size;
            if cursor >= buffer.len() {
                return Err(TexturesError::TruncatedInput);
            }
            buffer[cursor] = line.thickness;
            cursor += 1;
            Ok(cursor)
        }
        Shape::Circle(circle) => {
            let mut cursor = 0;
            let size = circle.center.encode(&mut buffer[cursor..])?;
            cursor += size;
            if cursor + 2 > buffer.len() {
                return Err(TexturesError::TruncatedInput);
            }
            buffer[cursor] = circle.radius_from;
            buffer[cursor + 1] = circle.radius_to;
            cursor += 2;
            Ok(cursor)
        }
    }
}
