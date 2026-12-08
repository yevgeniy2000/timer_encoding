use super::*;
#[cfg(feature = "encoder")]
use super::encoder::*;
#[cfg(feature = "encoder")]
use crate::value::*;
use alloc::vec;

#[test]
#[cfg(feature = "encoder")]
fn test_color_texture_table() {
    let mut collector = TextureCollector::new();
    let color = ColorValue::Static(StaticColorValue::new(Color::new(255, 0, 0)));
    collector.add(Texture::Color(color.clone()));

    let mut buffer = [0u8; 128];
    let size = collector.build(&mut buffer, 4).unwrap();
    
    assert_eq!(buffer[0..2], 1u16.to_le_bytes());
    assert_eq!(buffer[2], 0x00); // Texture kind Color
    
    let (table, consumed) = TexturesTable::decode(&buffer[..size], 4, 65535).unwrap();
    assert_eq!(consumed, size);
    assert_eq!(table.textures.len(), 1);
    if let Texture::Color(c) = &table.textures[0] {
        assert_eq!(c, &color);
    } else {
        panic!("Expected color texture");
    }
}

#[test]
#[cfg(feature = "encoder")]
fn test_linear_gradient() {
    let mut collector = TextureCollector::new();
    let stops = vec![
        GradientStop { position: 0, color: ColorValue::Static(StaticColorValue::new(Color::new(0, 0, 0))) },
        GradientStop { position: 255, color: ColorValue::Static(StaticColorValue::new(Color::new(255, 255, 255))) },
    ];
    let gradient = LinearGradient {
        direction: AngleValue::Static(StaticAngleValue::new(Angle::new(64))), // Top to bottom
        stops,
    };
    collector.add(Texture::Gradient(Gradient::Linear(gradient.clone())));

    let mut buffer = [0u8; 256];
    let size = collector.build(&mut buffer, 4).unwrap();
    
    let (table, consumed) = TexturesTable::decode(&buffer[..size], 4, 65535).unwrap();
    assert_eq!(consumed, size);
    if let Texture::Gradient(Gradient::Linear(g)) = &table.textures[0] {
        assert_eq!(g.direction, gradient.direction);
        assert_eq!(g.stops.len(), 2);
        assert_eq!(g.stops[0].position, 0);
        assert_eq!(g.stops[1].position, 255);
    } else {
        panic!("Expected linear gradient texture");
    }
}

#[test]
#[cfg(feature = "encoder")]
fn test_2d_gradient() {
    let mut collector = TextureCollector::new();
    let points = vec![
        GradientPoint { 
            position: PositionValue::Static(StaticPositionValue::new(Position::new(0, 0))),
            color: ColorValue::Static(StaticColorValue::new(Color::new(255, 0, 0))) 
        },
        GradientPoint { 
            position: PositionValue::Static(StaticPositionValue::new(Position::new(100, 100))),
            color: ColorValue::Static(StaticColorValue::new(Color::new(0, 255, 0))) 
        },
    ];
    let gradient = TwoDimensionalGradient { points };
    collector.add(Texture::Gradient(Gradient::TwoDimensional(gradient.clone())));

    let mut buffer = [0u8; 256];
    let size = collector.build(&mut buffer, 4).unwrap();
    
    let (table, consumed) = TexturesTable::decode(&buffer[..size], 4, 65535).unwrap();
    assert_eq!(consumed, size);
    if let Texture::Gradient(Gradient::TwoDimensional(g)) = &table.textures[0] {
        assert_eq!(g.points.len(), 2);
    } else {
        panic!("Expected 2D gradient texture");
    }
}

#[test]
#[cfg(feature = "encoder")]
fn test_canvas_with_icon() {
    let mut collector = TextureCollector::new();
    let canvas = Canvas {
        elements: vec![CanvasElement::Icon(IconId::WeatherSun)],
    };
    collector.add(Texture::Canvas(canvas));

    let mut buffer = [0u8; 128];
    let size = collector.build(&mut buffer, 4).unwrap();
    
    let (table, _) = TexturesTable::decode(&buffer[..size], 4, 0x05000000).unwrap();
    if let Texture::Canvas(c) = &table.textures[0] {
        assert_eq!(c.elements.len(), 1);
        assert_eq!(c.elements[0], CanvasElement::Icon(IconId::WeatherSun));
    } else {
        panic!("Expected canvas texture");
    }
}

#[test]
#[cfg(feature = "embedded-graphics")]
fn test_text_shape_get_font() {
    use crate::value::PositionValue;
    use crate::value::StaticPositionValue;
    use crate::value::Position;
    use super::{TextShape, VerticalAnchor, HorizontalAnchor};

    let ts = TextShape {
        position: PositionValue::Static(StaticPositionValue::new(Position::new(0, 0))),
        vertical_anchor: VerticalAnchor::Top,
        horizontal_anchor: HorizontalAnchor::Left,
        font_id: 0,
        font_height: 24,
        text_id: vec![1, 2, 3],
    };

    let font = ts.get_font();
    // No easy way to check height in FontRenderer without drawing, 
    // but at least we can verify it doesn't panic and returns a renderer.
    let _ = font;

    let ts_small = TextShape {
        font_height: 10,
        ..ts.clone()
    };
    let _ = ts_small.get_font();

    let ts_large = TextShape {
        font_height: 200,
        ..ts.clone()
    };
    let _ = ts_large.get_font();
}

#[test]
#[cfg(feature = "encoder")]
fn test_canvas_with_all_shapes() {
    let mut collector = TextureCollector::new();
    let color_handle = collector.add(Texture::Color(ColorValue::Static(StaticColorValue::new(Color::new(0, 0, 0)))));
    
    let shapes = vec![
        Shape::Text(TextShape {
            position: PositionValue::Static(StaticPositionValue::new(Position::new(0, 0))),
            vertical_anchor: VerticalAnchor::Middle,
            horizontal_anchor: HorizontalAnchor::Center,
            font_id: 1,
            font_height: 12,
            text_id: vec![1, 2, 3, 4],
        }),
        Shape::Rect(RectShape {
            from: PositionValue::Static(StaticPositionValue::new(Position::new(0, 0))),
            to: PositionValue::Static(StaticPositionValue::new(Position::new(10, 10))),
        }),
        Shape::Line(LineShape {
            from: PositionValue::Static(StaticPositionValue::new(Position::new(0, 0))),
            to: PositionValue::Static(StaticPositionValue::new(Position::new(10, 0))),
            thickness: 2,
        }),
        Shape::Circle(CircleShape {
            center: PositionValue::Static(StaticPositionValue::new(Position::new(5, 5))),
            radius_from: 0,
            radius_to: 5,
        }),
    ];

    let elements = shapes.into_iter().map(|s| {
        CanvasElement::TexturedShape(TexturedShape {
            shape: s,
            texture_id: color_handle.id(),
        })
    }).collect();

    collector.add(Texture::Canvas(Canvas { elements }));

    let mut buffer = [0u8; 512];
    let size = collector.build(&mut buffer, 4).unwrap();
    
    let (table, _) = TexturesTable::decode(&buffer[..size], 4, 0x05000000).unwrap();
    if let Texture::Canvas(c) = &table.textures[1] {
        assert_eq!(c.elements.len(), 4);
    } else {
        panic!("Expected canvas texture at index 1");
    }
}

#[test]
#[cfg(feature = "encoder")]
fn test_texture_reference_validation() {
    let mut collector = TextureCollector::new();
    let h1 = collector.add(Texture::Color(ColorValue::Static(StaticColorValue::new(Color::new(0, 0, 0)))));
    
    // Valid reference (to h1)
    let canvas_valid = Canvas {
        elements: vec![CanvasElement::TexturedShape(TexturedShape {
            shape: Shape::Rect(RectShape {
                from: PositionValue::Static(StaticPositionValue::new(Position::new(0, 0))),
                to: PositionValue::Static(StaticPositionValue::new(Position::new(10, 10))),
            }),
            texture_id: h1.id(),
        })],
    };
    collector.add(Texture::Canvas(canvas_valid));

    let mut buffer = [0u8; 256];
    let size = collector.build(&mut buffer, 4).unwrap();
    assert!(TexturesTable::decode(&buffer[..size], 4, 65535).is_ok());

    // Invalid reference (to self or future)
    let mut invalid_buffer = buffer;
    // The second texture is the canvas. Its texture_id is at some offset.
    // Let's manually construct an invalid sequence for decoding.
    
    // Texture 0: 1 (kind) + 7 (ColorValue) = 8 bytes.
    // Table Header: 2 bytes.
    // Texture 0 starts at 2. Ends at 10.
    // Texture 1 (Canvas) starts at 10.
    // Canvas kind: 10.
    // Element count: 11, 12.
    // Element 0 kind: 13.
    // Shape kind: 14.
    // Rect payload: from (8 bytes: 15..23), to (8 bytes: 23..31).
    // Texture ID: 31, 32.
    
    let tid_offset = 31;
    assert_eq!(invalid_buffer[tid_offset..tid_offset + 2], 0u16.to_le_bytes()); // Currently points to 0
    
    // Set reference to 1 (self)
    invalid_buffer[tid_offset..tid_offset + 2].copy_from_slice(&1u16.to_le_bytes());
    assert_eq!(TexturesTable::decode(&invalid_buffer[..size], 4, 65535).unwrap_err(), TexturesError::InvalidReference);

    // Set reference to 2 (future)
    invalid_buffer[tid_offset..tid_offset + 2].copy_from_slice(&2u16.to_le_bytes());
    assert_eq!(TexturesTable::decode(&invalid_buffer[..size], 4, 65535).unwrap_err(), TexturesError::InvalidReference);
}

#[test]
fn test_rejection_of_invalid_values() {
    // Invalid texture kind
    let buf = [1, 0, 0x03]; // 1 texture, kind 0x03
    assert_eq!(TexturesTable::decode(&buf, 4, 65535).unwrap_err(), TexturesError::InvalidDiscriminant);

    // Invalid gradient kind
    let buf = [1, 0, 0x01, 0x02]; // 1 texture, Gradient, kind 0x02
    assert_eq!(TexturesTable::decode(&buf, 4, 65535).unwrap_err(), TexturesError::InvalidDiscriminant);

    // Invalid anchor
    // ... more detailed tests can be added
}

#[test]
#[cfg(feature = "encoder")]
fn test_texture_collector_deduplication() {
    let mut collector = TextureCollector::new();
    let c1 = Texture::Color(ColorValue::Static(StaticColorValue::new(Color::new(255, 0, 0))));
    let h1 = collector.add(c1.clone());
    let h2 = collector.add(c1);
    assert_eq!(h1, h2);
    assert_eq!(h1.id(), 0);
}

#[test]
fn test_truncated_input() {
    let buf = [1, 0]; // 1 texture expected, but end of buffer
    assert_eq!(TexturesTable::decode(&buf, 4, 65535).unwrap_err(), TexturesError::TruncatedInput);
}

#[test]
#[cfg(feature = "encoder")]
fn test_empty_gradient_rejection() {
    let grad = Gradient::TwoDimensional(TwoDimensionalGradient { points: vec![] });
    let mut collector = TextureCollector::new();
    collector.add(Texture::Gradient(grad));
    let mut buffer = [0u8; 128];
    assert_eq!(collector.build(&mut buffer, 4).unwrap_err(), TexturesError::EmptyGradient);
}

#[test]
fn test_linear_gradient_non_increasing_stops() {
    let mut buf = vec![1, 0, 0x01, 0x00, 0, 0, 0, 0, 0, 2]; // 1 texture, Gradient, Linear, Direction(0), 2 stops
    buf.push(100); // Stop 0 position
    buf.extend_from_slice(&[0,0,0,0, 255, 0, 0]); // Stop 0 color (Red, static)
    buf.push(100); // Stop 1 position (EQUAL to stop 0)
    buf.extend_from_slice(&[0,0,0,0, 0, 255, 0]); // Stop 1 color
    
    assert_eq!(TexturesTable::decode(&buf, 4, 65535).unwrap_err(), TexturesError::InvalidLength);
}

#[test]
fn test_invalid_anchor() {
    let mut buf = vec![1, 0, 0x02, 1, 0, 0x00, 0x00]; // 1 texture, Canvas, 1 element, TexturedShape, TextShape
    buf.extend_from_slice(&[0,0,0,0, 0, 0, 0, 0]); // PositionValue (static 0,0) - 4 bytes period + 4 bytes pos
    buf.push(0b11000000); // Anchor V=3 (invalid), H=0, Font=0
    buf.push(12); // font_height
    buf.extend_from_slice(&[0,0,0,0]); // text_id
    buf.extend_from_slice(&[0,0]); // texture_id
    
    assert_eq!(TexturesTable::decode(&buf, 4, 65535).unwrap_err(), TexturesError::InvalidAnchor);
}
