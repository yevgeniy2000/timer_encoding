use super::*;

#[test]
#[cfg(feature = "encoder")]
fn test_static_color_encoding_decoding() {
    use crate::value::encoder::ValueEncoder;
    let color = Color::new(255, 128, 64);
    let static_value = StaticColorValue::new(color);
    let mut buffer = [0u8; 3];
    
    let size = static_value.encode(&mut buffer).unwrap();
    assert_eq!(size, 3);
    assert_eq!(buffer, [255, 128, 64]);

    let (decoded, decoded_size) = StaticColorValue::decode(&buffer).unwrap();
    assert_eq!(decoded_size, 3);
    assert_eq!(decoded.color, color);
}

#[test]
#[cfg(feature = "encoder")]
fn test_static_position_encoding_decoding() {
    use crate::value::encoder::ValueEncoder;
    let pos = Position::new(-100, 200);
    let static_value = StaticPositionValue::new(pos);
    let mut buffer = [0u8; 4];

    let size = static_value.encode(&mut buffer).unwrap();
    assert_eq!(size, 4);
    
    let x_bytes = (-100i16).to_le_bytes();
    let y_bytes = 200i16.to_le_bytes();
    assert_eq!(buffer[0..2], x_bytes);
    assert_eq!(buffer[2..4], y_bytes);

    let (decoded, decoded_size) = StaticPositionValue::decode(&buffer).unwrap();
    assert_eq!(decoded_size, 4);
    assert_eq!(decoded.position, pos);
}

#[test]
fn test_insufficient_buffer() {
    #[cfg(feature = "encoder")]
    {
        use crate::value::encoder::ValueEncoder;
        let color = Color::new(1, 2, 3);
        let static_color = StaticColorValue::new(color);
        let mut buffer = [0u8; 2];
        assert_eq!(static_color.encode(&mut buffer), Err(ValueError::InvalidBufferLength));
    }
    
    let buffer = [0u8; 2];
    assert_eq!(StaticColorValue::decode(&buffer), Err(ValueError::InvalidBufferLength));

    #[cfg(feature = "encoder")]
    {
        use crate::value::encoder::ValueEncoder;
        let pos = Position::new(1, 2);
        let static_pos = StaticPositionValue::new(pos);
        let mut buffer = [0u8; 3];
        assert_eq!(static_pos.encode(&mut buffer), Err(ValueError::InvalidBufferLength));
    }
    let buffer = [0u8; 3];
    assert_eq!(StaticPositionValue::decode(&buffer), Err(ValueError::InvalidBufferLength));
}

#[test]
#[cfg(feature = "encoder")]
fn test_position_boundaries() {
    use crate::value::encoder::ValueEncoder;
    let boundaries = [
        Position::new(i16::MIN, i16::MIN),
        Position::new(i16::MAX, i16::MAX),
        Position::new(i16::MIN, i16::MAX),
        Position::new(0, 0),
    ];
    
    for pos in boundaries {
        let static_value = StaticPositionValue::new(pos);
        let mut buffer = [0u8; 4];
        static_value.encode(&mut buffer).unwrap();
        let (decoded, _) = StaticPositionValue::decode(&buffer).unwrap();
        assert_eq!(decoded.position, pos);
    }
}

#[test]
fn test_timing_functions() {
    use interpolation::TimingFunction;
    let tf = TimingFunction::Linear;
    assert_eq!(tf.map(0.0), 0.0);
    assert_eq!(tf.map(0.5), 0.5);
    assert_eq!(tf.map(1.0), 1.0);

    let tf = TimingFunction::EaseIn;
    assert_eq!(tf.map(0.0), 0.0);
    assert_eq!(tf.map(0.5), 0.25);
    assert_eq!(tf.map(1.0), 1.0);

    let tf = TimingFunction::EaseOut;
    assert_eq!(tf.map(0.0), 0.0);
    assert_eq!(tf.map(0.5), 0.75);
    assert_eq!(tf.map(1.0), 1.0);

    let tf = TimingFunction::EaseInOut;
    assert_eq!(tf.map(0.0), 0.0);
    assert_eq!(tf.map(0.5), 0.5);
    assert_eq!(tf.map(1.0), 1.0);
    assert!(tf.map(0.25) < 0.25);
    assert!(tf.map(0.75) > 0.75);

    let tf = TimingFunction::Step;
    assert_eq!(tf.map(0.0), 0.0);
    assert_eq!(tf.map(0.5), 0.0);
    assert_eq!(tf.map(0.999), 0.0);
    assert_eq!(tf.map(1.0), 1.0);
}

#[test]
fn test_interpolation_i16() {
    use interpolation::interpolate_i16;
    assert_eq!(interpolate_i16(0, 100, 0.0), 0);
    assert_eq!(interpolate_i16(0, 100, 0.5), 50);
    assert_eq!(interpolate_i16(0, 100, 1.0), 100);
    assert_eq!(interpolate_i16(0, 100, 0.254), 25);
    assert_eq!(interpolate_i16(0, 100, 0.256), 26);
    // Halfway cases away from zero
    assert_eq!(interpolate_i16(0, 10, 0.05), 1);
    assert_eq!(interpolate_i16(0, -10, 0.05), -1);
}

#[test]
fn test_interpolation_color_rgb() {
    use interpolation::{interpolate_color, ColorInterpolationSpace};
    let c1 = Color::new(0, 0, 0);
    let c2 = Color::new(255, 255, 255);
    let mid = interpolate_color(c1, c2, 0.5, ColorInterpolationSpace::Rgb);
    assert_eq!(mid, Color::new(128, 128, 128));
}

#[test]
fn test_interpolation_color_hsl() {
    use interpolation::{interpolate_color, ColorInterpolationSpace};
    // Red to Green in HSL
    let c1 = Color::new(255, 0, 0); // H=0, S=1, L=0.5
    let c2 = Color::new(0, 255, 0); // H=120, S=1, L=0.5
    let mid = interpolate_color(c1, c2, 0.5, ColorInterpolationSpace::Hsl);
    // H should be 60 -> Yellow
    assert_eq!(mid, Color::new(255, 255, 0));
    
    // Shortest path test: Red (0) to Blue (240) -> should go through -120 (Red -> Magenta -> Blue)
    let c3 = Color::new(0, 0, 255); // H=240
    let mid2 = interpolate_color(c1, c3, 0.5, ColorInterpolationSpace::Hsl);
    // H = (0 + (240-360))/2 = -60 = 300 -> Magenta
    assert_eq!(mid2, Color::new(255, 0, 255));
    
    // Achromatic test
    let gray = Color::new(128, 128, 128);
    let red = Color::new(255, 0, 0);
    let mid3 = interpolate_color(gray, red, 0.5, ColorInterpolationSpace::Hsl);
    assert!(mid3.r > mid3.g && mid3.g == mid3.b);
}

#[test]
fn test_interpolation_color_lab() {
    use interpolation::{interpolate_color, ColorInterpolationSpace};
    let c1 = Color::new(255, 0, 0);
    let c2 = Color::new(0, 0, 255);
    let mid = interpolate_color(c1, c2, 0.5, ColorInterpolationSpace::Lab);
    // Lab interpolation should give a more perceptually uniform midpoint than RGB
    assert_ne!(mid, interpolate_color(c1, c2, 0.5, ColorInterpolationSpace::Rgb));
    // Verify it returns a valid color
    assert!(mid.r > 0 || mid.g > 0 || mid.b > 0);
}

#[test]
fn test_time_based_color_evaluation() {
    let c1 = Color::new(255, 0, 0);
    let c2 = Color::new(0, 255, 0);
    let tb_color = TimeBasedColorValue {
        period_ms: 1000,
        offset_ms: 0,
        keyframes: alloc::vec![
            Keyframe { time_ms: 200, value: c1 },
            Keyframe { time_ms: 800, value: c2 },
        ],
        segments: alloc::vec![
            ColorSegment { timing: TimingFunction::Linear, color_space: ColorInterpolationSpace::Rgb },
        ],
    };
    tb_color.validate().unwrap();

    // Before first keyframe
    assert_eq!(tb_color.evaluate(0), c1);
    assert_eq!(tb_color.evaluate(100), c1);
    // At first keyframe
    assert_eq!(tb_color.evaluate(200), c1);
    // Between keyframes
    let mid = tb_color.evaluate(500);
    assert_eq!(mid, Color::new(128, 128, 0));
    // At second keyframe
    assert_eq!(tb_color.evaluate(800), c2);
    // After second keyframe
    assert_eq!(tb_color.evaluate(900), c2);
    // Periodic wrapping
    assert_eq!(tb_color.evaluate(1200), c1);
    assert_eq!(tb_color.evaluate(1500), mid);
}

#[test]
fn test_time_based_offset() {
    let c1 = Color::new(255, 0, 0);
    let c2 = Color::new(0, 255, 0);
    let tb_color = TimeBasedColorValue {
        period_ms: 1000,
        offset_ms: 500, // Offset by 500ms
        keyframes: alloc::vec![
            Keyframe { time_ms: 0, value: c1 },
            Keyframe { time_ms: 1000, value: c2 },
        ],
        segments: alloc::vec![
            ColorSegment { timing: TimingFunction::Linear, color_space: ColorInterpolationSpace::Rgb },
        ],
    };
    
    // At timestamp 0, phase should be (0 + 500) % 1000 = 500
    let mid = tb_color.evaluate(0);
    assert_eq!(mid, Color::new(128, 128, 0));
}

#[test]
fn test_color_value_decoding_static() {
    let mut buffer = [0u8; 7];
    buffer[0..4].copy_from_slice(&0u32.to_le_bytes());
    buffer[4] = 255; buffer[5] = 128; buffer[6] = 64;

    let (val, size) = ColorValue::decode(&buffer).unwrap();
    assert_eq!(size, 7);
    if let ColorValue::Static(s) = val {
        assert_eq!(s.color, Color::new(255, 128, 64));
    } else {
        panic!("Expected static");
    }
}

#[test]
fn test_position_value_decoding_static() {
    let mut buffer = [0u8; 8];
    buffer[0..4].copy_from_slice(&0u32.to_le_bytes());
    buffer[4..6].copy_from_slice(&(-100i16).to_le_bytes());
    buffer[6..8].copy_from_slice(&200i16.to_le_bytes());

    let (val, size) = PositionValue::decode(&buffer).unwrap();
    assert_eq!(size, 8);
    if let PositionValue::Static(s) = val {
        assert_eq!(s.position, Position::new(-100, 200));
    } else {
        panic!("Expected static");
    }
}

#[test]
fn test_color_value_decoding_dynamic() {
    let mut buffer = alloc::vec![0u8; 1024];
    let period = 1000u32;
    let offset = 100u32;
    let count = 2u16;

    buffer[0..4].copy_from_slice(&period.to_le_bytes());
    buffer[4..8].copy_from_slice(&offset.to_le_bytes());
    buffer[8..10].copy_from_slice(&count.to_le_bytes());

    // Keyframe 1: 0ms, Red
    buffer[10..14].copy_from_slice(&0u32.to_le_bytes());
    buffer[14] = 255; buffer[15] = 0; buffer[16] = 0;
    
    // Segment 1: EaseInOut + Lab
    #[cfg(feature = "encoder")]
    let seg = ColorSegment { timing: TimingFunction::EaseInOut, color_space: ColorInterpolationSpace::Lab };
    #[cfg(feature = "encoder")]
    {
        buffer[17] = seg.encode();
    }
    #[cfg(not(feature = "encoder"))]
    {
        buffer[17] = (3 & 0x07) | ((2 & 0x03) << 3); // EaseInOut=3, Lab=2
    }

    // Keyframe 2: 1000ms, Blue
    buffer[18..22].copy_from_slice(&1000u32.to_le_bytes());
    buffer[22] = 0; buffer[23] = 0; buffer[24] = 255;

    let (val, size) = ColorValue::decode(&buffer[..25]).unwrap();
    assert_eq!(size, 25);
    if let ColorValue::Dynamic(d) = val {
        assert_eq!(d.period_ms, period);
        assert_eq!(d.offset_ms, offset);
        assert_eq!(d.keyframes.len(), 2);
        assert_eq!(d.segments.len(), 1);
        assert_eq!(d.segments[0].timing, TimingFunction::EaseInOut);
        assert_eq!(d.segments[0].color_space, ColorInterpolationSpace::Lab);
    } else {
        panic!("Expected dynamic");
    }
}

#[test]
fn test_position_value_decoding_dynamic() {
    let mut buffer = alloc::vec![0u8; 1024];
    let period = 1000u32;
    let offset = 0u32;
    let count = 2u16;

    buffer[0..4].copy_from_slice(&period.to_le_bytes());
    buffer[4..8].copy_from_slice(&offset.to_le_bytes());
    buffer[8..10].copy_from_slice(&count.to_le_bytes());

    // Keyframe 1: 0ms, (0,0)
    buffer[10..14].copy_from_slice(&0u32.to_le_bytes());
    buffer[14..16].copy_from_slice(&0i16.to_le_bytes());
    buffer[16..18].copy_from_slice(&0i16.to_le_bytes());

    // Segment 1: Step
    #[cfg(feature = "encoder")]
    let seg = PositionSegment { timing: TimingFunction::Step };
    #[cfg(feature = "encoder")]
    {
        buffer[18] = seg.encode();
    }
    #[cfg(not(feature = "encoder"))]
    {
        buffer[18] = 4 & 0x07; // Step=4
    }

    // Keyframe 2: 1000ms, (10,10)
    buffer[19..23].copy_from_slice(&1000u32.to_le_bytes());
    buffer[23..25].copy_from_slice(&10i16.to_le_bytes());
    buffer[25..27].copy_from_slice(&10i16.to_le_bytes());

    let (val, size) = PositionValue::decode(&buffer[..27]).unwrap();
    assert_eq!(size, 27);
    if let PositionValue::Dynamic(d) = val {
        assert_eq!(d.segments[0].timing, TimingFunction::Step);
        assert_eq!(d.evaluate(500), Position::new(0,0));
        assert_eq!(d.evaluate(999), Position::new(0,0));
        assert_eq!(d.evaluate(1000), Position::new(0,0));
    } else {
        panic!("Expected dynamic");
    }
}

#[test]
#[cfg(feature = "encoder")]
fn test_static_angle_encoding_decoding() {
    use crate::value::encoder::ValueEncoder;
    let angle = Angle::new(128);
    let static_value = StaticAngleValue::new(angle);
    let mut buffer = [0u8; 1];
    
    let size = static_value.encode(&mut buffer).unwrap();
    assert_eq!(size, 1);
    assert_eq!(buffer, [128]);

    let (decoded, decoded_size) = StaticAngleValue::decode(&buffer).unwrap();
    assert_eq!(decoded_size, 1);
    assert_eq!(decoded.angle, angle);
}

#[test]
fn test_interpolation_angle() {
    use interpolation::interpolate_angle;
    // Clockwise: 10 -> 20 (p=0.5) -> 15
    assert_eq!(interpolate_angle(10, 20, 0.5, true), 15);
    // Anti-clockwise: 10 -> 20 (p=0.5) -> 10 - 246*0.5 = 10 - 123 = -113 -> 143
    assert_eq!(interpolate_angle(10, 20, 0.5, false), 143);
    
    // Wrap test: 250 -> 10 clockwise (p=0.5)
    // Distance = (10 - 250) % 256 = 16. Mid = 250 + 8 = 258 -> 2
    assert_eq!(interpolate_angle(250, 10, 0.5, true), 2);
    
    // Wrap test: 10 -> 250 anti-clockwise (p=0.5)
    // Distance = (10 - 250) % 256 = -240 % 256 = 16. Mid = 10 - 8 = 2
    assert_eq!(interpolate_angle(10, 250, 0.5, false), 2);
}

#[test]
fn test_angle_value_decoding_static() {
    let mut buffer = [0u8; 5];
    buffer[0..4].copy_from_slice(&0u32.to_le_bytes());
    buffer[4] = 90;

    let (val, size) = AngleValue::decode(&buffer).unwrap();
    assert_eq!(size, 5);
    if let AngleValue::Static(s) = val {
        assert_eq!(s.angle, Angle::new(90));
    } else {
        panic!("Expected static");
    }
}

#[test]
fn test_angle_value_decoding_dynamic() {
    let mut buffer = alloc::vec![0u8; 1024];
    let period = 1000u32;
    let offset = 0u32;
    let count = 2u16;

    buffer[0..4].copy_from_slice(&period.to_le_bytes());
    buffer[4..8].copy_from_slice(&offset.to_le_bytes());
    buffer[8..10].copy_from_slice(&count.to_le_bytes());

    // Keyframe 1: 0ms, 0
    buffer[10..14].copy_from_slice(&0u32.to_le_bytes());
    buffer[14] = 0;
    
    // Segment 1: Linear + Clockwise
    buffer[15] = (0 & 0x07) | (1 << 3); 

    // Keyframe 2: 1000ms, 128
    buffer[16..20].copy_from_slice(&1000u32.to_le_bytes());
    buffer[20] = 128;

    let (val, size) = AngleValue::decode(&buffer[..21]).unwrap();
    assert_eq!(size, 21);
    if let AngleValue::Dynamic(d) = val {
        assert_eq!(d.segments[0].clockwise, true);
        assert_eq!(d.evaluate(500).value, 64);
    } else {
        panic!("Expected dynamic");
    }
}
