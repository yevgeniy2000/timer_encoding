pub mod titillium;

#[cfg(test)]
mod tests {
    use super::titillium::FONT_TITILLIUM_16;

    #[test]
    fn test_font_loading() {
        assert_eq!(FONT_TITILLIUM_16.character_size.width, 15);
        assert_eq!(FONT_TITILLIUM_16.character_size.height, 16);
    }
}
