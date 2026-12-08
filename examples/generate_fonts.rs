use fontdue::Font;
use std::fs;
use std::path::Path;

fn main() {
    let font_data = fs::read("TitilliumWeb-Regular.ttf").expect("Failed to read font file");
    let font = fontdue::Font::from_bytes(font_data, fontdue::FontSettings::default()).expect("Failed to parse font");

    // Including a very small size to match the 4x6 sample style if needed, 
    // but the issue says "up to 128". Let's do a few.
    let sizes = [16, 24, 32, 48, 64, 80, 96, 128];

    let mut output = String::new();
    output.push_str("use embedded_graphics::mono_font::{MonoFont, DecorationDimensions};\n");
    output.push_str("use embedded_graphics::image::ImageRaw;\n");
    output.push_str("use embedded_graphics::geometry::Size;\n");
    output.push_str("use crate::mono_font::mapping;\n\n");

    for &size in &sizes {
        let (char_width, atlas_width) = generate_font(&font, size);
        
        let name = format!("FONT_TITILLIUM_{}", size);
        let raw_path = format!("../../fonts/raw/ascii/titillium_{}.raw", size);
        
        output.push_str(&format!(
            "pub const {}: MonoFont = MonoFont {{\n",
            name
        ));
        output.push_str(&format!(
            "    image: ImageRaw::new(include_bytes!(\"{}\"), {}),\n",
            raw_path, atlas_width
        ));
        output.push_str("    glyph_mapping: mapping::ASCII,\n");
        output.push_str(&format!(
            "    character_size: Size::new({}, {}),\n",
            char_width, size
        ));
        output.push_str("    character_spacing: 0,\n");
        output.push_str(&format!("    baseline: {},\n", (size as f32 * 0.8) as u32));
        output.push_str(&format!(
            "    underline: DecorationDimensions::new({}, 1),\n",
            (size as f32 * 0.8 + 2.0) as i32,
        ));
        output.push_str(&format!(
            "    strikethrough: DecorationDimensions::new({}, 1),\n",
            (size as i32 / 2),
        ));
        output.push_str("};\n\n");
    }

    fs::write("src/fonts/titillium.rs", output).expect("Failed to write titillium.rs");
}

fn generate_font(font: &Font, size: u32) -> (u32, u32) {
    let mut glyphs = Vec::new();
    let mut max_width = 0;
    
    // ASCII 32..=126 (95 characters)
    for c in 32u8..=126 {
        let (metrics, bitmap) = font.rasterize(c as char, size as f32);
        glyphs.push((metrics, bitmap));
        if metrics.width > max_width { max_width = metrics.width; }
    }

    let char_width = max_width as u32;
    let char_height = size as usize;
    let glyphs_per_row = 16usize;
    let atlas_width = char_width * glyphs_per_row as u32;
    let num_rows = (glyphs.len() + glyphs_per_row - 1) / glyphs_per_row;
    let atlas_height = char_height * num_rows;

    let mut atlas = vec![0u8; (atlas_width as usize * atlas_height + 7) / 8];

    for (i, (metrics, bitmap)) in glyphs.iter().enumerate() {
        let gx = (i % glyphs_per_row) as u32 * char_width;
        let gy = (i / glyphs_per_row) as u32 * char_height as u32;

        let baseline = (size as f32 * 0.8) as i32;

        for y in 0..metrics.height {
            for x in 0..metrics.width {
                if bitmap[y * metrics.width + x] > 127 {
                    let ax = gx + x as u32;
                    let ay = (gy as i32 + baseline - metrics.height as i32 - metrics.ymin + y as i32) as usize;
                    
                    if ay < (gy as usize + char_height) && ax < (gx + char_width) {
                        let bit_idx = ay * atlas_width as usize + ax as usize;
                        atlas[bit_idx / 8] |= 1 << (7 - (bit_idx % 8));
                    }
                }
            }
        }
    }

    let filename = format!("fonts/raw/ascii/titillium_{}.raw", size);
    fs::write(&filename, &atlas).expect("Failed to write raw file");
    (char_width, atlas_width)
}
