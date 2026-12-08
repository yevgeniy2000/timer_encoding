#[cfg(feature = "embedded-graphics")]
use u8g2_fonts::FontRenderer;

pub const TITILLIUM_16_DATA: &[u8] = include_bytes!("../../fonts/u8g2/titillium_16.bin");
pub const TITILLIUM_24_DATA: &[u8] = include_bytes!("../../fonts/u8g2/titillium_24.bin");
pub const TITILLIUM_32_DATA: &[u8] = include_bytes!("../../fonts/u8g2/titillium_32.bin");
pub const TITILLIUM_48_DATA: &[u8] = include_bytes!("../../fonts/u8g2/titillium_48.bin");
pub const TITILLIUM_64_DATA: &[u8] = include_bytes!("../../fonts/u8g2/titillium_64.bin");
pub const TITILLIUM_80_DATA: &[u8] = include_bytes!("../../fonts/u8g2/titillium_80.bin");
pub const TITILLIUM_96_DATA: &[u8] = include_bytes!("../../fonts/u8g2/titillium_96.bin");
pub const TITILLIUM_128_DATA: &[u8] = include_bytes!("../../fonts/u8g2/titillium_128.bin");


#[cfg(feature = "embedded-graphics")]
fn strip_header(data: &'static [u8]) -> &'static [u8] {
    // The U8G2 font data starts with glyph_cnt_low, glyph_cnt_high.
    // In our files, the name is prepended, and the first null byte is usually glyph_cnt_high (0x00).
    // So the font actually starts one byte before the first null byte.
    if let Some(pos) = data.iter().position(|&b| b == 0) {
        if pos > 0 {
            &data[pos - 1..]
        } else {
            data
        }
    } else {
        data
    }
}

#[cfg(feature = "embedded-graphics")]
pub fn get_titillium_font(font_height: u8) -> FontRenderer {
    use crate::fonts::titillium::*;
    let data = match font_height {
        0..=16 => TITILLIUM_16_DATA,
        17..=24 => TITILLIUM_24_DATA,
        25..=32 => TITILLIUM_32_DATA,
        33..=48 => TITILLIUM_48_DATA,
        49..=64 => TITILLIUM_64_DATA,
        65..=80 => TITILLIUM_80_DATA,
        81..=96 => TITILLIUM_96_DATA,
        _ => TITILLIUM_128_DATA,
    };
    FontRenderer::new_from_raw_data(strip_header(data))
}

