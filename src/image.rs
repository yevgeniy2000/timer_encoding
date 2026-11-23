/// A raw image data.
pub struct ImageRaw<'a> {
    pub data: &'a [u8],
    pub width: u32,
}

impl<'a> ImageRaw<'a> {
    pub const fn new(data: &'a [u8], width: u32) -> Self {
        Self { data, width }
    }
}
