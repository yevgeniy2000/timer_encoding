pub(crate) mod encoding;
pub(crate) mod renderer;
pub(crate) mod names;
pub(crate) mod utils;

#[cfg(feature = "encoder")]
pub mod encoder;

#[cfg(test)]
mod tests;

pub use renderer::{render_format, DateTimeValue};

/// Renders a millisecond timestamp using the specified format byte.
///
/// The `millis` value is interpreted as a duration or a point in time depending on the format.
/// The `format_byte` defines the output structure (e.g., HH:MM:SS).
pub fn render_millis(millis: u64, format_byte: u8, buffer: &mut dyn core::fmt::Write) -> core::fmt::Result {
    render_format(DateTimeValue::Millis(millis), format_byte, buffer)
}
