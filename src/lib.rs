//! Compact time and date format encoding (1 byte).
//!
//! # Usage
//!
//! ## Time Formatting (Decoding)
//! ```rust
//! # extern crate alloc;
//! # use alloc::string::String;
//! use timer_encoding::time_format::render_millis;
//!
//! let mut buf = String::new();
//! let format_byte = 0x06; // Example byte
//! render_millis(3661000, format_byte, &mut buf).unwrap();
//! ```
//!
//! ## Timer Configuration (Decoding)
//! ```rust
//! use timer_encoding::{Timer6, Timer};
//! let bytes = [0x00; 6];
//! let timer = Timer6::new(&bytes).unwrap();
//! let offset = timer.offset();
//! ```
//!
//! ## Encoding (Optional feature `encoder`)
//! ```rust
//! #[cfg(feature = "encoder")]
//! {
//!     use timer_encoding::encoder;
//!     // Time format
//!     let format_byte = encoder::hour_minute(false, true);
//!     // Timer configuration
//!     let mut buf = [0u8; 6];
//!     encoder::encode_timer6(1000, 0, &mut buf).unwrap();
//! }
//! ```
//!
//! # Binary Encoding
//!
//! A format byte is interpreted as follows:
//!
//! ## Time Formats (Bit 7 = 0)
//! Format: `0RRRRROL`
//! - `RRRRR` (Bits 6-2): Range Index (0-23)
//!   - 0: Hour, 1: Hour-Minute, 2: Hour-Second
//!   - 3-8: Hour to Subsecond (Deci/Centi/Milli with ./,)
//!   - 9: Minute, 10: Minute-Second, 11-16: Minute to Subsecond
//!   - 17: Second, 18-23: Second to Subsecond
//! - `O` (Bit 1): Overflow Bit (1 = allows values > modulo)
//! - `L` (Bit 0): Leading Zero Bit (1 = at least two digits)
//!
//! ## Time Formats Group B (Bit 7 = 1, Bit 6 = 0)
//! Format: `10XXXXXX`
//! - `XXXXXX` (Bits 5-0):
//!   - 0-9: Special formats (Hour-Minute . / Space, Deci, Centi, Milli) with overflow
//!   - 10-12: Subsecond ranges (Deci-Centi, Deci-Milli, Centi-Milli)
//!   - 13-52: 12-hour formats (H, H:M, H:M:S, H.M.S) with 4 AM/PM suffixes and L-bit
//!   - 53-62: 24-hour special formats (Hour.Minute, etc.) with L-bit
//!
//! ## Date Formats (Bit 7 = 1, Bit 6 = 1)
//! Format: `11XXXXXX`
//! - `XXXXXX` (Bits 5-0):
//!   - 0-1: YYYY-MM-DD, YYYY-MM
//!   - 2-17: Day-Month-Year (4 separators * L-bit * Year length)
//!   - 18-29: German (6 variants * name length)
//!   - 30-49: English (10 variants * name length)
//!   - 50-51: Calendar Week (L-bit)

#![no_std]
extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

pub mod time_format;
pub mod timer_configuration;
pub mod timer_configurations;
pub mod timed_strings;
pub mod value;
pub mod textures;
pub mod timer_segments;
pub mod timer_message;
pub mod geometry;
pub mod image;
#[cfg(feature = "embedded-graphics")]
pub mod fonts;

#[cfg(feature = "embedded-graphics")]
pub unsafe fn get_image_raw_data<'a>(image: &embedded_graphics::image::ImageRaw<'a, embedded_graphics::pixelcolor::BinaryColor>) -> &'a [u8] {
    let ptr: *const _ = image;
    let data_slice_ptr: *const &[u8] = ptr as *const &[u8];
    unsafe { *data_slice_ptr }
}

pub use time_format::{render_millis, render_format, DateTimeValue};
pub use timer_configuration::{Timer, Timer6, Timer8, Timer12, TimerRef, TimerConfigurationError};
pub use timer_configurations::{TimerConfigurations, TimerConfigurationsError};
pub use timed_strings::{TimedStrings, TimedStringsError, TimerProvider};
pub use textures::{TexturesTable, TexturesError};
pub use timer_segments::{TimerSegments, TimerSegmentsError};
pub use timer_message::{TimerMessage, TimerMessageError};

#[cfg(feature = "encoder")]
pub mod encoder {
    pub use crate::time_format::encoder::*;
    pub use crate::timer_configuration::encoder::*;
    pub use crate::timer_configurations::encoder::{self as configurations_encoder, TimerConfigParams};
    pub use crate::value::{ColorValue, PositionValue, AngleValue};
    pub use crate::textures::{VerticalAnchor, HorizontalAnchor, IconId};
    pub use crate::timed_strings::encoder as strings_encoder;
    pub use crate::value::encoder as value_encoder;
    pub use crate::textures::encoder as textures_encoder;
    pub use crate::timer_segments::encoder as segments_encoder;
    pub use crate::timer_message::{TimerMessageEncoder, TimerMessageBuilder};
    pub use crate::timer_message::builder::*;
}
