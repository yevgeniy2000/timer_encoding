use alloc::string::String;
use alloc::vec::Vec;
use alloc::boxed::Box;
#[cfg(feature = "embedded-graphics")]
use u8g2_fonts::FontRenderer;
use crate::timer_message::{TimerMessage, TimerMessageError};
use crate::timer_configurations::encoder::{TimerConfigParams, create_configurations_buffer};
use crate::timed_strings::creation::{TimedStringCollector, TimedString};
use crate::textures::encoder::{TextureCollector};
use crate::textures::{
    Canvas as InternalCanvas, CanvasElement as InternalCanvasElement,
    TexturedShape as InternalTexturedShape, Shape as InternalShape,
    TextShape as InternalTextShape, RectShape as InternalRectShape,
    LineShape as InternalLineShape, CircleShape as InternalCircleShape,
    Texture as InternalTexture, IconId, VerticalAnchor, HorizontalAnchor,
};
use crate::value::{PositionValue, ColorValue};
use crate::timer_segments::creation::{TimerSequenceCollector, TimerSegment as InternalTimerSegment, TimerSegmentHandle as InternalTimerSegmentHandle};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimerHandle(usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextHandle(usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextureHandle(usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimerSegmentHandle(usize);

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Text(TextShape),
    Rect(RectShape),
    Line(LineShape),
    Circle(CircleShape),
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextShape {
    pub text: TextHandle,
    pub position: PositionValue,
    pub vertical_anchor: VerticalAnchor,
    pub horizontal_anchor: HorizontalAnchor,
    pub font_id: u8,
    pub font_height: u8,
}

impl TextShape {
    pub fn new(text: TextHandle, position: PositionValue, horizontal_anchor: HorizontalAnchor, vertical_anchor: VerticalAnchor, font_id: u8, font_height: u8) -> Self {
        Self { text, position, horizontal_anchor, vertical_anchor, font_id, font_height }
    }

    #[cfg(feature = "embedded-graphics")]
    pub fn get_font(&self) -> FontRenderer {
        crate::fonts::titillium::get_titillium_font(self.font_height)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RectShape {
    pub from: PositionValue,
    pub to: PositionValue,
}

impl RectShape {
    pub fn new(from: PositionValue, to: PositionValue) -> Self {
        Self { from, to }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LineShape {
    pub from: PositionValue,
    pub to: PositionValue,
    pub thickness: u8,
}

impl LineShape {
    pub fn new(from: PositionValue, to: PositionValue, thickness: u8) -> Self {
        Self { from, to, thickness }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CircleShape {
    pub center: PositionValue,
    pub radius_from: u8,
    pub radius_to: u8,
}

impl CircleShape {
    pub fn new(center: PositionValue, radius_from: u8, radius_to: u8) -> Self {
        Self { center, radius_from, radius_to }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TexturedShape {
    pub shape: Shape,
    pub texture: TextureHandle,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CanvasElement {
    TexturedShape(TexturedShape),
    Icon(IconId),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Canvas {
    pub elements: Vec<CanvasElement>,
}

impl Canvas {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_textured_shape(mut self, shape: impl Into<Shape>, texture: TextureHandle) -> Self {
        self.elements.push(CanvasElement::TexturedShape(TexturedShape {
            shape: shape.into(),
            texture,
        }));
        self
    }

    pub fn add_icon(mut self, icon: IconId) -> Self {
        self.elements.push(CanvasElement::Icon(icon));
        self
    }
}

impl From<TextShape> for Shape {
    fn from(s: TextShape) -> Self { Shape::Text(s) }
}
impl From<RectShape> for Shape {
    fn from(s: RectShape) -> Self { Shape::Rect(s) }
}
impl From<LineShape> for Shape {
    fn from(s: LineShape) -> Self { Shape::Line(s) }
}
impl From<CircleShape> for Shape {
    fn from(s: CircleShape) -> Self { Shape::Circle(s) }
}

pub enum Texture {
    Color(ColorValue),
    Gradient(crate::textures::Gradient),
    Canvas(Canvas),
}

pub struct TimerMessageBuilder {
    playback_start_timestamp_ms: u64,
    timers: Vec<TimerConfigParams>,
    strings: Vec<TimedStringSource>,
    textures: Vec<Texture>,
    segments: Vec<TimerSegmentSource>,
    starting_segment: Option<TimerSegmentHandle>,
}

enum TimedStringSource {
    Raw(String),
    Timer(TimerHandle, u8),
    Composed(Vec<TextHandle>),
}

enum TimerSegmentSource {
    Raw {
        duration_ms: u64,
        canvas: Canvas,
    },
    Composed {
        repetition_count: u8,
        sequence: Vec<TimerSegmentHandle>,
    },
}

impl TimerMessageBuilder {
    pub fn new() -> Self {
        Self {
            playback_start_timestamp_ms: 0,
            timers: Vec::new(),
            strings: Vec::new(),
            textures: Vec::new(),
            segments: Vec::new(),
            starting_segment: None,
        }
    }

    pub fn set_playback_start_timestamp_ms(&mut self, timestamp_ms: u64) {
        self.playback_start_timestamp_ms = timestamp_ms;
    }

    pub fn add_timer_configuration(&mut self, params: TimerConfigParams) -> TimerHandle {
        if let Some(pos) = self.timers.iter().position(|t| t == &params) {
            TimerHandle(pos)
        } else {
            let handle = TimerHandle(self.timers.len());
            self.timers.push(params);
            handle
        }
    }

    pub fn add_string(&mut self, s: impl Into<String>) -> TextHandle {
        let s = s.into();
        // Simple deduplication here, although TimedStringCollector also does it.
        // But we need to keep track of handles.
        let source = TimedStringSource::Raw(s);
        // We could deduplicate here but it's tricky with Composed.
        // Let's just push and let the collector handle actual deduplication if we want to be perfect,
        // but for handles to be reused we should deduplicate here.
        self.intern_string(source)
    }

    pub fn add_timer_string(&mut self, timer: TimerHandle, format: u8) -> TextHandle {
        self.intern_string(TimedStringSource::Timer(timer, format))
    }
    
    pub fn add_composed_string(&mut self, parts: &[TextHandle]) -> TextHandle {
        self.intern_string(TimedStringSource::Composed(parts.to_vec()))
    }

    fn intern_string(&mut self, source: TimedStringSource) -> TextHandle {
        // Need a way to compare TimedStringSource
        for (i, existing) in self.strings.iter().enumerate() {
            if match (existing, &source) {
                (TimedStringSource::Raw(s1), TimedStringSource::Raw(s2)) => s1 == s2,
                (TimedStringSource::Timer(h1, f1), TimedStringSource::Timer(h2, f2)) => h1 == h2 && f1 == f2,
                (TimedStringSource::Composed(v1), TimedStringSource::Composed(v2)) => v1 == v2,
                _ => false,
            } {
                return TextHandle(i);
            }
        }
        let handle = TextHandle(self.strings.len());
        self.strings.push(source);
        handle
    }

    pub fn add_texture(&mut self, texture: Texture) -> TextureHandle {
        for (i, existing) in self.textures.iter().enumerate() {
            if existing == &texture {
                return TextureHandle(i);
            }
        }
        let handle = TextureHandle(self.textures.len());
        self.textures.push(texture);
        handle
    }

    pub fn add_raw_segment(&mut self, duration_ms: u64, canvas: Canvas) -> TimerSegmentHandle {
        self.intern_segment(TimerSegmentSource::Raw { duration_ms, canvas })
    }

    pub fn add_composed_segment(&mut self, repetition_count: u8, sequence: &[TimerSegmentHandle]) -> TimerSegmentHandle {
        self.intern_segment(TimerSegmentSource::Composed { repetition_count, sequence: sequence.to_vec() })
    }

    fn intern_segment(&mut self, source: TimerSegmentSource) -> TimerSegmentHandle {
        for (i, existing) in self.segments.iter().enumerate() {
            if match (existing, &source) {
                (TimerSegmentSource::Raw { duration_ms: d1, canvas: c1 }, TimerSegmentSource::Raw { duration_ms: d2, canvas: c2 }) => d1 == d2 && c1 == c2,
                (TimerSegmentSource::Composed { repetition_count: r1, sequence: s1 }, TimerSegmentSource::Composed { repetition_count: r2, sequence: s2 }) => r1 == r2 && s1 == s2,
                _ => false,
            } {
                return TimerSegmentHandle(i);
            }
        }
        let handle = TimerSegmentHandle(self.segments.len());
        self.segments.push(source);
        handle
    }

    pub fn set_starting_segment(&mut self, handle: TimerSegmentHandle) {
        self.starting_segment = Some(handle);
    }

    pub fn build(self) -> Result<TimerMessage<'static>, TimerMessageError> {
        // 1. Assign Timer IDs
        let mut config_buf = Vec::new();
        config_buf.resize(self.timers.len() * 10 + 20, 0); // Estimation
        let (config_size, timer_positions) = create_configurations_buffer(&self.timers, &mut config_buf)?;
        config_buf.truncate(config_size);
        let leaked_configs = config_buf.into_boxed_slice();
        let leaked_configs_ref: &'static [u8] = Box::leak(leaked_configs);
        
        let timer_id_width = if self.timers.is_empty() {
             1 
        } else {
             let temp_configs = crate::timer_configurations::TimerConfigurations::new(leaked_configs_ref)?;
             temp_configs.get_position_length() as usize
        };

        // 2. Resolve Strings
        let mut strings_collector = TimedStringCollector::new(timer_id_width);
        
        // We need to map our TextHandle to TimedStringHandle
        let mut text_handles = Vec::with_capacity(self.strings.len());
        
        for s in &self.strings {
            let ts = self.resolve_timed_string_source(s, &timer_positions);
            text_handles.push(strings_collector.add(ts));
        }

        let mut strings_buf = Vec::new();
        strings_buf.resize(self.strings.len() * 64 + 1024, 0); // Estimation
        let (strings_size, string_ids) = strings_collector.build(&mut strings_buf)?;
        strings_buf.truncate(strings_size);
        let leaked_strings = strings_buf.into_boxed_slice();
        let leaked_strings_ref: &'static [u8] = Box::leak(leaked_strings);
        
        let text_id_size = if self.strings.is_empty() {
            1
        } else {
            let temp_strings = crate::timed_strings::TimedStrings::new(leaked_strings_ref, timer_id_width)?;
            temp_strings.string_id_size()
        };

        // 3. Resolve Textures
        let mut texture_collector = TextureCollector::new();
        
        // Maps our TextureHandle to internal TextureHandle (which has the ID)
        let mut texture_handle_map: Vec<crate::textures::encoder::TextureHandle> = Vec::with_capacity(self.textures.len());
        
        for tex in &self.textures {
            let internal_tex = self.resolve_texture(tex, Some(&texture_handle_map), &text_handles, &string_ids, text_id_size);
            let h = texture_collector.add(internal_tex);
            texture_handle_map.push(h);
        }
        
        let mut textures_buf = Vec::new();
        textures_buf.resize(self.textures.len() * 128 + 1024, 0); // Estimation
        let textures_size = texture_collector.build(&mut textures_buf, text_id_size)?;
        textures_buf.truncate(textures_size);
        let leaked_textures_ref: &'static [u8] = Box::leak(textures_buf.into_boxed_slice());
        
        // 4. Resolve Segments
        let unique_count = self.segments.len();
        let segment_id_len = if unique_count < 256 { 1 } else if unique_count < 65536 { 2 } else { 4 };
        
        let mut segment_collector = TimerSequenceCollector::new(segment_id_len, text_id_size, true);
        let mut segment_handle_map = Vec::with_capacity(self.segments.len());
        for seg in &self.segments {
            let internal_seg = self.resolve_segment(seg, &texture_handle_map, &text_handles, &string_ids, text_id_size);
            segment_handle_map.push(segment_collector.add(internal_seg));
        }
        
        let starting_handle = self.starting_segment.ok_or(TimerMessageError::ValueOutOfRange)?;
        let internal_starting_handle = segment_handle_map[starting_handle.0];
        
        let mut segments_buf = Vec::new();
        segments_buf.resize(self.segments.len() * 256 + 1024, 0); // Estimation
        let (segments_size, _) = segment_collector.build(internal_starting_handle, &mut segments_buf)?;
        segments_buf.truncate(segments_size);
        let leaked_segments_ref: &'static [u8] = Box::leak(segments_buf.into_boxed_slice());
        
        // 5. Final Message
        let timer_configurations = crate::timer_configurations::TimerConfigurations::new(leaked_configs_ref)?;
        let timed_strings = crate::timed_strings::TimedStrings::new(leaked_strings_ref, timer_id_width)?;
        timed_strings.validate_timer_ids(timer_configurations.total_count().unwrap_or(0) as u16)?;
        let textures = crate::textures::TexturesTable::decode(leaked_textures_ref, text_id_size, timed_strings.total_count() as u32)?.0;
        let timer_segments = crate::timer_segments::TimerSegments::new(leaked_segments_ref, texture_handle_map.len() as u16, text_id_size, timed_strings.total_count() as u32)?;

        Ok(TimerMessage {
            playback_start_timestamp_ms: self.playback_start_timestamp_ms,
            timer_configurations,
            timed_strings,
            textures,
            timer_segments,
        })
    }

    fn resolve_timed_string_source(&self, source: &TimedStringSource, timer_positions: &[u16]) -> TimedString {
        match source {
            TimedStringSource::Raw(s) => TimedString::Raw(s.clone()),
            TimedStringSource::Timer(h, format) => TimedString::Timer(*format, timer_positions[h.0]),
            TimedStringSource::Composed(parts) => {
                let mut ts_parts = Vec::with_capacity(parts.len());
                for p in parts {
                    ts_parts.push(self.resolve_timed_string_source(&self.strings[p.0], timer_positions));
                }
                TimedString::Composed(ts_parts)
            }
        }
    }

    fn resolve_texture(&self, tex: &Texture, texture_handle_map: Option<&[crate::textures::encoder::TextureHandle]>, text_handles: &[crate::timed_strings::creation::TimedStringHandle], string_ids: &crate::timed_strings::creation::TimedStringIds, text_id_size: usize) -> InternalTexture {
        match tex {
            Texture::Color(c) => InternalTexture::Color(c.clone()),
            Texture::Gradient(g) => InternalTexture::Gradient(g.clone()),
            Texture::Canvas(c) => InternalTexture::Canvas(self.resolve_canvas(c, texture_handle_map, text_handles, string_ids, text_id_size)),
        }
    }

    fn resolve_canvas(&self, canvas: &Canvas, texture_handle_map: Option<&[crate::textures::encoder::TextureHandle]>, text_handles: &[crate::timed_strings::creation::TimedStringHandle], string_ids: &crate::timed_strings::creation::TimedStringIds, text_id_size: usize) -> InternalCanvas {
        let mut elements = Vec::with_capacity(canvas.elements.len());
        for el in &canvas.elements {
            match el {
                CanvasElement::Icon(icon) => elements.push(InternalCanvasElement::Icon(*icon)),
                CanvasElement::TexturedShape(ts) => {
                    let texture_id = if let Some(map) = texture_handle_map {
                        if ts.texture.0 < map.len() {
                            map[ts.texture.0].id()
                        } else {
                            // Forward reference in textures is not supported by this builder's resolution order.
                            // But for segments it's always available.
                            ts.texture.0 as u16
                        }
                    } else {
                        ts.texture.0 as u16
                    };
                    elements.push(InternalCanvasElement::TexturedShape(InternalTexturedShape {
                        shape: self.resolve_shape(&ts.shape, text_handles, string_ids, text_id_size),
                        texture_id,
                    }));
                }
            }
        }
        InternalCanvas { elements }
    }

    fn resolve_shape(&self, shape: &Shape, text_handles: &[crate::timed_strings::creation::TimedStringHandle], string_ids: &crate::timed_strings::creation::TimedStringIds, text_id_size: usize) -> InternalShape {
        match shape {
            Shape::Text(ts) => {
                let handle = text_handles[ts.text.0];
                let id = string_ids.get(handle);
                let mut text_id = Vec::new();
                let bytes = id.to_le_bytes();
                text_id.extend_from_slice(&bytes[..text_id_size]);
                InternalShape::Text(InternalTextShape {
                    position: ts.position.clone(),
                    vertical_anchor: ts.vertical_anchor,
                    horizontal_anchor: ts.horizontal_anchor,
                    font_id: ts.font_id,
                    font_height: ts.font_height,
                    text_id,
                })
            }
            Shape::Rect(rs) => InternalShape::Rect(InternalRectShape { from: rs.from.clone(), to: rs.to.clone() }),
            Shape::Line(ls) => InternalShape::Line(InternalLineShape { from: ls.from.clone(), to: ls.to.clone(), thickness: ls.thickness }),
            Shape::Circle(cs) => InternalShape::Circle(InternalCircleShape { center: cs.center.clone(), radius_from: cs.radius_from, radius_to: cs.radius_to }),
        }
    }

    fn resolve_segment(&self, seg: &TimerSegmentSource, texture_handle_map: &[crate::textures::encoder::TextureHandle], text_handles: &[crate::timed_strings::creation::TimedStringHandle], string_ids: &crate::timed_strings::creation::TimedStringIds, text_id_size: usize) -> InternalTimerSegment {
        match seg {
            TimerSegmentSource::Raw { duration_ms, canvas } => InternalTimerSegment::Raw {
                duration_ms: *duration_ms,
                canvas: self.resolve_canvas(canvas, Some(texture_handle_map), text_handles, string_ids, text_id_size),
            },
            TimerSegmentSource::Composed { repetition_count, sequence } => {
                // Here we need internal handles. 
                // But TimerSequenceCollector::add takes a TimerSegment which uses our TimerSegmentHandle.
                // Wait, TimerSegment in creation.rs uses its own TimerSegmentHandle.
                // I need to convert our sequence to a sequence of internal handles.
                // Actually, TimerSequenceCollector::intern already handles this if I pass it correctly.
                // No, I need to pass InternalTimerSegment to intern.
                let seq: Vec<InternalTimerSegmentHandle> = sequence.iter().map(|h| InternalTimerSegmentHandle(h.0)).collect();
                InternalTimerSegment::Composed {
                    repetition_count: *repetition_count,
                    sequence: seq,
                }
            }
        }
    }
}

impl PartialEq for Texture {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Texture::Color(c1), Texture::Color(c2)) => c1 == c2,
            (Texture::Gradient(g1), Texture::Gradient(g2)) => g1 == g2,
            (Texture::Canvas(c1), Texture::Canvas(c2)) => c1 == c2,
            _ => false,
        }
    }
}
