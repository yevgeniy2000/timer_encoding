use crate::geometry::Size;
use crate::image::ImageRaw;

pub mod mapping;

pub struct DecorationDimensions {
    pub offset: i32,
    pub thickness: u32,
}

impl DecorationDimensions {
    pub const fn new(offset: i32, thickness: u32) -> Self {
        Self { offset, thickness }
    }
}

pub struct MonoFont<'a> {
    pub image: ImageRaw<'a>,
    pub glyph_mapping: &'a mapping::GlyphMapping,
    pub character_size: Size,
    pub character_spacing: u32,
    pub baseline: u32,
    pub underline: DecorationDimensions,
    pub strikethrough: DecorationDimensions,
}
