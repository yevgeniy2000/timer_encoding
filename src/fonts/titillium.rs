use crate::mono_font::{MonoFont, DecorationDimensions, mapping};
use crate::image::ImageRaw;
use crate::geometry::Size;

pub const FONT_TITILLIUM_16: MonoFont = MonoFont {
    image: ImageRaw::new(include_bytes!("../../fonts/raw/ascii/titillium_16.raw"), 240),
    glyph_mapping: &mapping::ASCII,
    character_size: Size::new(15, 16),
    character_spacing: 0,
    baseline: 12,
    underline: DecorationDimensions::new(14, 1),
    strikethrough: DecorationDimensions::new(8, 1),
};

pub const FONT_TITILLIUM_24: MonoFont = MonoFont {
    image: ImageRaw::new(include_bytes!("../../fonts/raw/ascii/titillium_24.raw"), 352),
    glyph_mapping: &mapping::ASCII,
    character_size: Size::new(22, 24),
    character_spacing: 0,
    baseline: 19,
    underline: DecorationDimensions::new(21, 1),
    strikethrough: DecorationDimensions::new(12, 1),
};

pub const FONT_TITILLIUM_32: MonoFont = MonoFont {
    image: ImageRaw::new(include_bytes!("../../fonts/raw/ascii/titillium_32.raw"), 464),
    glyph_mapping: &mapping::ASCII,
    character_size: Size::new(29, 32),
    character_spacing: 0,
    baseline: 25,
    underline: DecorationDimensions::new(27, 1),
    strikethrough: DecorationDimensions::new(16, 1),
};

pub const FONT_TITILLIUM_48: MonoFont = MonoFont {
    image: ImageRaw::new(include_bytes!("../../fonts/raw/ascii/titillium_48.raw"), 688),
    glyph_mapping: &mapping::ASCII,
    character_size: Size::new(43, 48),
    character_spacing: 0,
    baseline: 38,
    underline: DecorationDimensions::new(40, 1),
    strikethrough: DecorationDimensions::new(24, 1),
};

pub const FONT_TITILLIUM_64: MonoFont = MonoFont {
    image: ImageRaw::new(include_bytes!("../../fonts/raw/ascii/titillium_64.raw"), 912),
    glyph_mapping: &mapping::ASCII,
    character_size: Size::new(57, 64),
    character_spacing: 0,
    baseline: 51,
    underline: DecorationDimensions::new(53, 1),
    strikethrough: DecorationDimensions::new(32, 1),
};

pub const FONT_TITILLIUM_80: MonoFont = MonoFont {
    image: ImageRaw::new(include_bytes!("../../fonts/raw/ascii/titillium_80.raw"), 1136),
    glyph_mapping: &mapping::ASCII,
    character_size: Size::new(71, 80),
    character_spacing: 0,
    baseline: 64,
    underline: DecorationDimensions::new(66, 1),
    strikethrough: DecorationDimensions::new(40, 1),
};

pub const FONT_TITILLIUM_96: MonoFont = MonoFont {
    image: ImageRaw::new(include_bytes!("../../fonts/raw/ascii/titillium_96.raw"), 1376),
    glyph_mapping: &mapping::ASCII,
    character_size: Size::new(86, 96),
    character_spacing: 0,
    baseline: 76,
    underline: DecorationDimensions::new(78, 1),
    strikethrough: DecorationDimensions::new(48, 1),
};

pub const FONT_TITILLIUM_128: MonoFont = MonoFont {
    image: ImageRaw::new(include_bytes!("../../fonts/raw/ascii/titillium_128.raw"), 1824),
    glyph_mapping: &mapping::ASCII,
    character_size: Size::new(114, 128),
    character_spacing: 0,
    baseline: 102,
    underline: DecorationDimensions::new(104, 1),
    strikethrough: DecorationDimensions::new(64, 1),
};

