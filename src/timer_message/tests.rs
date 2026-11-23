#[cfg(test)]
mod tests {
    use crate::TimerMessage;
    use crate::TimerMessageError;
    #[cfg(feature = "encoder")]
    use crate::encoder::TimerMessageEncoder;
    
    use alloc::vec;
    #[cfg(feature = "encoder")]
    use alloc::vec::Vec;
    #[cfg(feature = "encoder")]
    use crate::timer_configurations::encoder::{TimerConfigParams, create_configurations_buffer};
    #[cfg(feature = "encoder")]
    use crate::timed_strings::creation::{TimedStringCollector, TimedString};
    #[cfg(feature = "encoder")]
    use crate::textures::encoder::{TextureCollector};
    #[cfg(feature = "encoder")]
    use crate::textures::{Canvas, CanvasElement, TexturedShape, Shape, TextShape, Texture, HorizontalAnchor, VerticalAnchor};
    #[cfg(feature = "encoder")]
    use crate::value::*;
    #[cfg(feature = "encoder")]
    use crate::timer_segments::creation::{TimerSequenceCollector, TimerSegment};

    #[test]
    fn test_decode_invalid_header() {
        let mut buf = vec![0u8; 10];
        
        // Truncated
        assert_eq!(TimerMessage::decode(&buf[..5]).unwrap_err(), TimerMessageError::TruncatedMessage);
        
        // Invalid Magic
        buf[0..4].copy_from_slice(b"WRNG");
        assert_eq!(TimerMessage::decode(&buf).unwrap_err(), TimerMessageError::InvalidMagic);
        
        // Invalid Version
        buf[0..4].copy_from_slice(b"TMRM");
        buf[4] = 0x02;
        assert_eq!(TimerMessage::decode(&buf).unwrap_err(), TimerMessageError::UnsupportedVersion);
        
        // Invalid Flags
        buf[4] = 0x01;
        buf[5] = 0x01;
        assert_eq!(TimerMessage::decode(&buf).unwrap_err(), TimerMessageError::InvalidFlags);
    }

    #[test]
    #[cfg(feature = "encoder")]
    fn test_full_roundtrip() {
        // 1. Timer Configurations
        let mut config_buf = vec![0u8; 100];
        let (config_size, positions) = create_configurations_buffer(
            &[TimerConfigParams { offset: 1000, duration: 5000 }],
            &mut config_buf
        ).unwrap();
        let config_data = config_buf[..config_size].to_vec();
        let timer_id = positions[0];

        // 2. Timed Strings
        let timer_configurations = crate::timer_configurations::TimerConfigurations::new(&config_data).unwrap();
        let timer_id_width = timer_configurations.get_position_length() as usize;
        
        let mut strings_collector = TimedStringCollector::new(timer_id_width); 
        let handle = strings_collector.add(TimedString::Timer(0x01, timer_id));
        let mut strings_buf = vec![0u8; 100];
        let (strings_size, string_ids) = strings_collector.build(&mut strings_buf).unwrap();
        let strings_data = strings_buf[..strings_size].to_vec();
        let text_id = string_ids.get(handle);

        // 3. Textures
        let mut texture_collector = TextureCollector::new();
        // First add a color texture that will be used by the textured shape
        let color_handle = texture_collector.add(Texture::Color(ColorValue::Static(StaticColorValue::new(Color::new(255, 255, 255)))));
        
        // Canvas using the string
        let canvas = Canvas {
            elements: vec![CanvasElement::TexturedShape(TexturedShape {
                shape: Shape::Text(TextShape {
                    text_id: {
                        let mut v = Vec::new();
                        v.extend_from_slice(&text_id.to_le_bytes());
                        v
                    },
                    font_id: 16,
                    font_height: 12,
                    horizontal_anchor: HorizontalAnchor::Left,
                    vertical_anchor: VerticalAnchor::Top,
                    position: PositionValue::Static(StaticPositionValue::new(Position::new(0, 0))),
                }),
                texture_id: color_handle.id(),
            })]
        };
        let _tex_handle = texture_collector.add(Texture::Canvas(canvas.clone()));
        let mut tex_buf = vec![0u8; 1024];
        let tex_size = texture_collector.build(&mut tex_buf, 2).unwrap(); // text_id_size is 2
        let textures_data = tex_buf[..tex_size].to_vec();

        // 4. Timer Segments
        let mut segment_collector = TimerSequenceCollector::new(2, 2, true);
        let seg_handle = segment_collector.add(TimerSegment::Raw {
            duration_ms: 1000,
            canvas,
        });
        let mut seg_buf = vec![0u8; 1024];
        let (seg_size, _) = segment_collector.build(seg_handle, &mut seg_buf).unwrap();
        let segments_data = seg_buf[..seg_size].to_vec();

        // Build Message
        let encoder = TimerMessageEncoder::new(
            1234567890,
            config_data.clone(),
            strings_data.clone(),
            textures_data.clone(),
            segments_data.clone(),
        );

        let mut final_buf = vec![0u8; 2048];
        let total_size = encoder.encode(&mut final_buf).unwrap();

        // Verify binary format
        assert_eq!(&final_buf[0..4], b"TMRM");
        assert_eq!(final_buf[4], 0x01);
        assert_eq!(final_buf[5], 0x00);
        
        let body_len = u32::from_le_bytes(final_buf[6..10].try_into().unwrap()) as usize;
        assert_eq!(total_size, 10 + body_len);
        
        let body = &final_buf[10..total_size];
        let mut cursor = 0;

        // playback_start_timestamp_ms
        let ts = u64::from_le_bytes(body[cursor..cursor+8].try_into().unwrap());
        assert_eq!(ts, 1234567890);
        cursor += 8;
        
        // Configs
        let len1 = u32::from_le_bytes(body[cursor..cursor+4].try_into().unwrap()) as usize;
        assert_eq!(len1, config_data.len());
        cursor += 4;
        assert_eq!(&body[cursor..cursor+len1], &config_data);
        cursor += len1;
        
        // Strings
        let len2 = u32::from_le_bytes(body[cursor..cursor+4].try_into().unwrap()) as usize;
        assert_eq!(len2, strings_data.len());
        cursor += 4;
        assert_eq!(&body[cursor..cursor+len2], &strings_data);
        cursor += len2;
        
        // Textures
        let len3 = u32::from_le_bytes(body[cursor..cursor+4].try_into().unwrap()) as usize;
        assert_eq!(len3, textures_data.len());
        cursor += 4;
        assert_eq!(&body[cursor..cursor+len3], &textures_data);
        cursor += len3;
        
        // Segments
        let len4 = u32::from_le_bytes(body[cursor..cursor+4].try_into().unwrap()) as usize;
        assert_eq!(len4, segments_data.len());
        cursor += 4;
        assert_eq!(&body[cursor..cursor+len4], &segments_data);
        
        // Decode
        let (decoded, consumed) = TimerMessage::decode(&final_buf[..total_size]).unwrap();
        assert_eq!(consumed, total_size);
        assert_eq!(decoded.playback_start_timestamp_ms, 1234567890);

        // Test get_timer_segment_id_at_timestamp
        // playback_start_timestamp_ms = 1234567890
        // duration of first segment = 1000
        assert_eq!(decoded.get_timer_segment_id_at_timestamp(1234567890).unwrap(), 0);
        assert_eq!(decoded.get_timer_segment_id_at_timestamp(1234567890 + 500).unwrap(), 0);
        // Before start
        assert_eq!(decoded.get_timer_segment_id_at_timestamp(1000).unwrap(), 0);
        
        // Verify references
        assert_eq!(decoded.timer_configurations.get_position_length(), 1);
        assert_eq!(decoded.textures.textures.len(), 2);
        assert_eq!(decoded.timer_segments.texture_count, 2);
        
        // Test consecutive messages
        let mut two_messages = final_buf[..total_size].to_vec();
        two_messages.extend_from_slice(&final_buf[..total_size]);
        
        let (dec1, c1) = TimerMessage::decode(&two_messages).unwrap();
        assert_eq!(c1, total_size);
        let (dec2, c2) = TimerMessage::decode(&two_messages[c1..]).unwrap();
        assert_eq!(c2, total_size);
        assert_eq!(dec1.timer_segments.starting_id, dec2.timer_segments.starting_id);
    }

    struct MockProvider;
    impl crate::timed_strings::TimerProvider for MockProvider {
        fn get_timer_value(&self, _timer_id: u16, time: i64) -> Option<crate::time_format::DateTimeValue> {
            Some(crate::time_format::DateTimeValue::Millis(time as u64))
        }
    }

    #[test]
    #[cfg(feature = "encoder")]
    fn test_new_methods() {
        use crate::encoder::*;
        let mut builder = TimerMessageBuilder::new();
        builder.set_playback_start_timestamp_ms(1000);

        // Segment 1: 500ms
        let mut canvas1 = Canvas::new();
        // Add a rect with dynamic position
        let pos = PositionValue::Dynamic(TimeBasedPositionValue {
            period_ms: 1000,
            offset_ms: 0,
            keyframes: vec![
                Keyframe { time_ms: 0, value: Position::new(0, 0) },
                Keyframe { time_ms: 1000, value: Position::new(100, 100) },
            ],
            segments: vec![
                PositionSegment { timing: TimingFunction::Linear }
            ]
        });
        let color_val = ColorValue::new_static(255, 0, 0);
        let color_tex = builder.add_texture(Texture::Color(color_val));
        canvas1 = canvas1.add_textured_shape(RectShape::new(
            pos,
            PositionValue::new_static(10, 10)
        ), color_tex);
        
        let seg1 = builder.add_raw_segment(500, canvas1);
        builder.set_starting_segment(seg1);

        let msg = builder.build().unwrap();
        let provider = MockProvider;

        // get_timer_segment_id_at_timestamp
        assert_eq!(msg.get_timer_segment_id_at_timestamp(1000).unwrap(), 0);
        assert_eq!(msg.get_timer_segment_id_at_timestamp(1200).unwrap(), 0);
        
        // get_remaining_segment_duration
        assert_eq!(msg.get_remaining_segment_duration(1000).unwrap(), 500);
        assert_eq!(msg.get_remaining_segment_duration(1200).unwrap(), 300);

        // get_next_segment_change_timestamp
        assert_eq!(msg.get_next_segment_change_timestamp(1200).unwrap(), Some(1500));

        // has_changed
        // At 1000ms, pos is (0,0). At 1100ms, 10% of 100px = 10px.
        let val_a = msg.get_canvas_at_timestamp(1000, &provider).unwrap();
        let val_b = msg.get_canvas_at_timestamp(1100, &provider).unwrap();
        assert_ne!(val_a, val_b);
        assert!(msg.has_changed(1000, 1100, &provider)); 
        assert!(!msg.has_changed(1000, 1000, &provider));

        // get_canvas_at_timestamp
        let ev_canvas = msg.get_canvas_at_timestamp(1100, &provider).unwrap();
        assert_eq!(ev_canvas.elements.len(), 1);
        if let crate::textures::EvaluatedElement::Shape { shape, .. } = &ev_canvas.elements[0] {
            if let crate::textures::EvaluatedShape::Rect { from, .. } = shape {
                // 100ms since start of playback (1100 - 1000)
                // Period is 1000ms. Phase is 100ms.
                // Linear 0 to 100 over 1000ms. At 100ms it is 10.
                assert_eq!(from.x, 10);
                assert_eq!(from.y, 10);
            } else { panic!("Wrong shape"); }
        } else { panic!("Wrong element"); }

        // to_flat_buffer
        let flat = ev_canvas.to_flat_buffer();
        assert!(flat.len() > 0);
        assert_eq!(flat[0..4], 1u32.to_le_bytes()); // Count
    }

    #[test]
    fn test_inconsistent_lengths() {
        let mut buf = vec![0u8; 100];
        buf[0..4].copy_from_slice(b"TMRM");
        buf[4] = 0x01;
        buf[5] = 0x00;
        
        // Body length is 20, but we provide less for components
        buf[6..10].copy_from_slice(&20u32.to_le_bytes());
        
        // 1. Configs length 10
        buf[10..14].copy_from_slice(&10u32.to_le_bytes());
        // Remaining body space: 20 - 4 - 10 = 6
        // Need 3 more length fields (4 bytes each) -> 12 bytes. 
        // 6 < 12, so it should fail.
        
        let err = TimerMessage::decode(&buf[..30]).unwrap_err();
        match err {
            TimerMessageError::InconsistentLength => (),
            TimerMessageError::TimedStringsError(crate::TimedStringsError::InvalidCounter) => (),
            TimerMessageError::TimerConfigurationsError(crate::TimerConfigurationsError::InvalidCounter) => (),
            _ => panic!("Expected InconsistentLength or TimedStringsError(InvalidCounter), got {:?}", err),
        }
    }

    #[test]
    #[cfg(feature = "encoder")]
    fn test_builder_api() {
        use crate::encoder::*;

        let mut builder = TimerMessageBuilder::new();

        // Define a timer configuration.
        let timer = builder.add_timer_configuration(TimerConfigParams { offset: 1000, duration: 5000 });

        // Define a timer string that references the timer configuration.
        let timer_text = builder.add_timer_string(timer, 0x01);

        // Define textures.
        let background_color = builder.add_texture(
            Texture::Color(ColorValue::Static(StaticColorValue::new(Color::new(0, 0, 255))))
        );

        let text_color = builder.add_texture(
            Texture::Color(ColorValue::Static(StaticColorValue::new(Color::new(255, 255, 255))))
        );

        // Construct a canvas.
        let screen = Canvas::new()
            // Draw the background rectangle first.
            .add_textured_shape(
                RectShape::new(
                    PositionValue::Static(StaticPositionValue::new(Position::new(0, 0))),
                    PositionValue::Static(StaticPositionValue::new(Position::new(100, 100))),
                ),
                background_color,
            )
            // Draw the timer text on top of the background.
            .add_textured_shape(
                TextShape::new(
                    timer_text,
                    PositionValue::Static(StaticPositionValue::new(Position::new(10, 10))),
                    HorizontalAnchor::Left,
                    VerticalAnchor::Top,
                    16,
                    12,
                ),
                text_color,
            );

        // Add a raw timer segment containing this canvas.
        let first_segment = builder.add_raw_segment(
            1000,
            screen,
        );

        // Optionally compose timer segments.
        let second_segment = builder.add_composed_segment(
            2,
            &[first_segment],
        );

        // Define the starting segment.
        builder.set_starting_segment(second_segment);

        // Build and encode the complete message.
        let message = builder.build().unwrap();
        let mut final_buf = vec![0u8; 2048];
        let total_size = message.encode(&mut final_buf).unwrap();

        // Verify the encoded message by decoding it back
        let (decoded, consumed) = TimerMessage::decode(&final_buf[..total_size]).unwrap();
        assert_eq!(consumed, total_size);

        // Verify resources are present
        assert_eq!(decoded.timer_configurations.total_count().unwrap(), 1);
        assert_eq!(decoded.textures.textures.len(), 2);
        
        // Verify segment structure
        let start_id = decoded.timer_segments.starting_id;
        let view = decoded.timer_segments.get_timer_segment(start_id).unwrap();
        match view {
            crate::timer_segments::TimerSegmentView::Composed { repetition_count, .. } => {
                assert_eq!(repetition_count, 2);
            }
            _ => panic!("Expected composed segment"),
        }
    }

    #[test]
    #[cfg(feature = "encoder")]
    fn test_builder_deduplication() {
        use crate::encoder::*;

        let mut builder = TimerMessageBuilder::new();

        // Identical timers
        let t1 = builder.add_timer_configuration(TimerConfigParams { offset: 1000, duration: 5000 });
        let t2 = builder.add_timer_configuration(TimerConfigParams { offset: 1000, duration: 5000 });
        assert_eq!(t1, t2);

        // Identical strings
        let s1 = builder.add_string("Hello");
        let s2 = builder.add_string("Hello");
        assert_eq!(s1, s2);

        // Identical timer strings
        let ts1 = builder.add_timer_string(t1, 0x01);
        let ts2 = builder.add_timer_string(t2, 0x01);
        assert_eq!(ts1, ts2);

        // Identical textures
        let tex1 = builder.add_texture(Texture::Color(ColorValue::Static(StaticColorValue::new(Color::new(255, 0, 0)))));
        let tex2 = builder.add_texture(Texture::Color(ColorValue::Static(StaticColorValue::new(Color::new(255, 0, 0)))));
        assert_eq!(tex1, tex2);

        let seg = builder.add_raw_segment(1000, Canvas::new());
        builder.set_starting_segment(seg);

        // Build and verify counts
        let message = builder.build().unwrap();
        assert_eq!(message.timer_configurations.total_count().unwrap(), 1);
        assert_eq!(message.textures.textures.len(), 1);
    }

    #[test]
    #[cfg(feature = "encoder")]
    fn test_builder_canvas_order() {
        use crate::encoder::*;

        let mut builder = TimerMessageBuilder::new();
        let color1 = builder.add_texture(Texture::Color(ColorValue::Static(StaticColorValue::new(Color::new(255, 0, 0)))));
        let color2 = builder.add_texture(Texture::Color(ColorValue::Static(StaticColorValue::new(Color::new(0, 255, 0)))));

        let canvas = Canvas::new()
            .add_textured_shape(RectShape::new(
                PositionValue::Static(StaticPositionValue::new(Position::new(0, 0))),
                PositionValue::Static(StaticPositionValue::new(Position::new(10, 10)))
            ), color1)
            .add_textured_shape(RectShape::new(
                PositionValue::Static(StaticPositionValue::new(Position::new(5, 5))),
                PositionValue::Static(StaticPositionValue::new(Position::new(15, 15)))
            ), color2);

        let seg = builder.add_raw_segment(1000, canvas);
        builder.set_starting_segment(seg);

        let message = builder.build().unwrap();
        let start_id = message.timer_segments.starting_id;
        let view = message.timer_segments.get_timer_segment(start_id).unwrap();
        
        if let crate::timer_segments::TimerSegmentView::Raw { canvas, .. } = view {
            assert_eq!(canvas.elements.len(), 2);
            if let crate::textures::CanvasElement::TexturedShape(ts) = &canvas.elements[0] {
                assert_eq!(ts.texture_id, 0); // Red
            } else { panic!("Expected textured shape"); }
            if let crate::textures::CanvasElement::TexturedShape(ts) = &canvas.elements[1] {
                assert_eq!(ts.texture_id, 1); // Green
            } else { panic!("Expected textured shape"); }
        } else { panic!("Expected raw segment"); }
    }

    #[test]
    #[cfg(feature = "encoder")]
    fn test_builder_invalid_handle() {
        use crate::encoder::*;
        let builder = TimerMessageBuilder::new();
        // Don't set starting segment
        let res = builder.build();
        assert!(res.is_err());
        assert_eq!(res.unwrap_err(), TimerMessageError::ValueOutOfRange);
    }

    #[test]
    #[cfg(feature = "encoder")]
    fn test_has_changed_optimized() {
        use crate::encoder::*;
        let mut builder = TimerMessageBuilder::new();
        builder.set_playback_start_timestamp_ms(1000);

        let timer_h = builder.add_timer_configuration(TimerConfigParams { offset: 0, duration: 10000 });

        // String 0: dynamic (shows millis)
        let _s0 = builder.add_timer_string(timer_h, 0x1C);
        // String 1: static
        let s1 = builder.add_string("Static");

        // Texture 0: dynamic color
        let _t0 = builder.add_texture(Texture::Color(ColorValue::Dynamic(TimeBasedColorValue {
            period_ms: 1000,
            offset_ms: 0,
            keyframes: vec![
                Keyframe { time_ms: 0, value: Color::new(0, 0, 0) },
                Keyframe { time_ms: 1000, value: Color::new(255, 255, 255) },
            ],
            segments: vec![ColorSegment { timing: TimingFunction::Linear, color_space: ColorInterpolationSpace::Rgb }]
        })));

        // Texture 1: static color
        let t1 = builder.add_texture(Texture::Color(ColorValue::new_static(255, 0, 0)));

        // Segment: uses only s1 (static) and t1 (static)
        let mut canvas = Canvas::new();
        canvas = canvas.add_textured_shape(TextShape::new(
            s1,
            PositionValue::new_static(0, 0),
            HorizontalAnchor::Left,
            VerticalAnchor::Top,
            0,
            12
        ), t1);

        let seg = builder.add_raw_segment(5000, canvas);
        builder.set_starting_segment(seg);

        let msg = builder.build().unwrap();
        
        struct MilliProvider;
        impl crate::timed_strings::TimerProvider for MilliProvider {
            fn get_timer_value(&self, _timer_id: u16, time: i64) -> Option<crate::time_format::DateTimeValue> {
                Some(crate::time_format::DateTimeValue::Millis(time as u64))
            }
        }
        let provider = MilliProvider;

        // 1. Unused dynamic elements don't trigger has_changed
        // s0 and t0 would change if they were used, but they are not in the segment's canvas.
        assert!(!msg.has_changed(1000, 1100, &provider));
        
        // 2. Used dynamic elements DO trigger has_changed
        let mut builder2 = TimerMessageBuilder::new();
        builder2.set_playback_start_timestamp_ms(1000);
        let timer_h2 = builder2.add_timer_configuration(TimerConfigParams { offset: 0, duration: 10000 });
        let s0_2 = builder2.add_timer_string(timer_h2, 0x1C);
        let t_static = builder2.add_texture(Texture::Color(ColorValue::new_static(255, 0, 0)));
        
        let mut canvas2 = Canvas::new();
        canvas2 = canvas2.add_textured_shape(TextShape::new(
            s0_2,
            PositionValue::new_static(0, 0),
            HorizontalAnchor::Left,
            VerticalAnchor::Top,
            0,
            12
        ), t_static);
        
        let seg2 = builder2.add_raw_segment(5000, canvas2);
        builder2.set_starting_segment(seg2);
        let msg2 = builder2.build().unwrap();
        
        assert!(msg2.has_changed(1000, 1100, &provider));
    }

    #[test]
    #[cfg(feature = "encoder")]
    fn test_reproduce_decoder_desync_bug() {
        use crate::TimerMessage;
        
        let mut body = Vec::new();
        
        // 0. playback_start_timestamp_ms (8 bytes)
        body.extend_from_slice(&0u64.to_le_bytes());
        
        // 1. timer_configurations (4 bytes len + payload)
        // 3 bytes payload for 0 timers of each type
        body.extend_from_slice(&3u32.to_le_bytes());
        body.push(0); // count6
        body.push(0); // count8
        body.push(0); // count10
        
        // 2. timed_strings (4 bytes len + payload)
        // We need > 256 strings to have text_id_size = 2.
        let mut strings_payload = Vec::new();
        strings_payload.push(0); // Settings: timer_id_width = 1
        strings_payload.push(255); strings_payload.push(2); // N = 257
        strings_payload.extend_from_slice(&0u16.to_le_bytes()); // T = 0
        strings_payload.extend_from_slice(&257u16.to_le_bytes()); // R = 257
        strings_payload.push(2); // offset_size = 2
        for i in 1..=257 {
            strings_payload.extend_from_slice(&(i as u16).to_le_bytes());
        }
        for _ in 0..257 {
            strings_payload.push(b'A');
        }
        strings_payload.push(1); // composed_offset_size
        
        body.extend_from_slice(&(strings_payload.len() as u32).to_le_bytes());
        body.extend_from_slice(&strings_payload);
        
        // 3. textures (4 bytes len + payload)
        let mut textures_payload = Vec::new();
        textures_payload.extend_from_slice(&1u16.to_le_bytes()); // count = 1
        textures_payload.push(0); // color
        textures_payload.extend_from_slice(&0u32.to_le_bytes()); // static period = 0
        textures_payload.push(255); textures_payload.push(255); textures_payload.push(255); // RGB
        
        body.extend_from_slice(&(textures_payload.len() as u32).to_le_bytes());
        body.extend_from_slice(&textures_payload);
        
        // 4. timer_segments (4 bytes len + payload)
        // id_len = 1. text_id_size = 2.
        let mut segments_payload = Vec::new();
        segments_payload.push(0); // settings: id_len = 1
        segments_payload.push(0); // starting_id = 0
        segments_payload.push(1); // n = 1
        segments_payload.push(1); // r = 1
        segments_payload.push(1); // raw_offset_size = 1
        
        let mut raw_segment = Vec::new();
        raw_segment.extend_from_slice(&1000u64.to_le_bytes()); // duration
        raw_segment.extend_from_slice(&1u16.to_le_bytes()); // 1 element
        raw_segment.push(0); // TexturedShape
        raw_segment.push(0); // Shape::Text
        raw_segment.extend_from_slice(&0u32.to_le_bytes()); // static position period = 0
        raw_segment.extend_from_slice(&0i16.to_le_bytes()); // x
        raw_segment.extend_from_slice(&0i16.to_le_bytes()); // y
        raw_segment.push(0); // anchor and font
        raw_segment.push(12); // font_height
        raw_segment.extend_from_slice(&256u16.to_le_bytes()); // text_id (2 bytes)
        raw_segment.extend_from_slice(&0u16.to_le_bytes()); // texture_id (2 bytes)
        
        segments_payload.push(raw_segment.len() as u8);
        segments_payload.extend_from_slice(&raw_segment);
        
        body.extend_from_slice(&(segments_payload.len() as u32).to_le_bytes());
        body.extend_from_slice(&segments_payload);
        
        let mut full_msg = Vec::new();
        full_msg.extend_from_slice(b"TMRM");
        full_msg.push(0x01); full_msg.push(0x00);
        full_msg.extend_from_slice(&(body.len() as u32).to_le_bytes());
        full_msg.extend_from_slice(&body);
        
        let (msg, _) = TimerMessage::decode(&full_msg).expect("Failed to decode message");
        let seg_view = msg.timer_segments.get_timer_segment(0).expect("Failed to get segment");
        
        // Nach dem Fix: Der Decoder sollte nun text_id_size=2 verwenden (da N=257) und die text_id korrekt lesen.
        // Das nächste Feld (texture_id) sollte ebenfalls korrekt als 0 gelesen werden.
        
        match seg_view {
            crate::timer_segments::TimerSegmentView::Raw { canvas, .. } => {
                let el = &canvas.elements[0];
                if let crate::textures::CanvasElement::TexturedShape(ts) = el {
                    if let crate::textures::Shape::Text(text_shape) = &ts.shape {
                        let decoded_text_id = {
                            let mut val = 0u64;
                            for (i, &b) in text_shape.text_id.iter().enumerate() {
                                val |= (b as u64) << (i * 8);
                            }
                            val
                        } as usize;
                        assert_eq!(decoded_text_id, 256, "Text ID wurde falsch dekodiert. Erwartet 256, erhalten {}", decoded_text_id);
                        assert_eq!(ts.texture_id, 0, "Texture ID wurde falsch dekodiert. Erwartet 0, erhalten {}", ts.texture_id);
                    } else {
                        panic!("Erwartet TextShape, erhalten {:?}", ts.shape);
                    }
                } else {
                    panic!("Erwartet TexturedShape, erhalten {:?}", el);
                }
            },
            _ => panic!("Erwartet Raw segment, erhalten {:?}", seg_view),
        }
    }
}
