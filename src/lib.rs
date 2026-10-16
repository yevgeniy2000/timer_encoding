//! Kompakte Zeit- und Datumsformatkodierung (1 Byte).
//!
//! # Anwendung
//!
//! ## Time Formatting (Decoding)
//! ```rust
//! use timer_encoding::time_format::render_millis;
//!
//! let mut buf = String::new();
//! let format_byte = 0x06; // Beispiel-Byte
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
//! ## Encoding (Optionales Feature `encoder`)
//! ```rust
//! #[cfg(feature = "encoder")]
//! {
//!     use timer_encoding::encoder;
//!     // Zeitformat
//!     let format_byte = encoder::hour_minute(false, true);
//!     // Timer-Konfiguration
//!     let mut buf = [0u8; 6];
//!     encoder::encode_timer6(1000, 0, &mut buf).unwrap();
//! }
//! ```
//!
//! # Binäre Kodierung
//!
//! Ein Format-Byte wird wie folgt interpretiert:
//!
//! ## Zeit-Formate (Bit 7 = 0)
//! Format: `0RRRRROL`
//! - `RRRRR` (Bit 6-2): Bereichs-Index (0-23)
//!   - 0: Stunde, 1: Stunde-Minute, 2: Stunde-Sekunde
//!   - 3-8: Stunde bis Subsekunde (Dezi/Zenti/Milli mit ./,)
//!   - 9: Minute, 10: Minute-Sekunde, 11-16: Minute bis Subsekunde
//!   - 17: Sekunde, 18-23: Sekunde bis Subsekunde
//! - `O` (Bit 1): Overflow-Bit (1 = erlaubt Werte > Modulo)
//! - `L` (Bit 0): Führende-Null-Bit (1 = mindestens zweistellig)
//!
//! ## Zeit-Formate Gruppe B (Bit 7 = 1, Bit 6 = 0)
//! Format: `10XXXXXX`
//! - `XXXXXX` (Bit 5-0):
//!   - 0-9: Spezialformate (Stunde-Minute . / Leer, Deci, Zenti, Milli) mit Overflow
//!   - 10-12: Subsekunden-Bereiche (Dezi-Zenti, Dezi-Milli, Zenti-Milli)
//!   - 13-52: 12-Stunden-Formate (H, H:M, H:M:S, H.M.S) mit 4 AM/PM-Suffixen und L-Bit
//!   - 53-62: 24-Stunden-Spezialformate (Stunde.Minute, etc.) mit L-Bit
//!
//! ## Datums-Formate (Bit 7 = 1, Bit 6 = 1)
//! Format: `11XXXXXX`
//! - `XXXXXX` (Bit 5-0):
//!   - 0-1: YYYY-MM-DD, YYYY-MM
//!   - 2-17: Tag-Monat-Jahr (4 Trennzeichen * L-Bit * Jahr-Länge)
//!   - 18-29: Deutsch (6 Varianten * Namenslänge)
//!   - 30-49: Englisch (10 Varianten * Namenslänge)
//!   - 50-51: Kalenderwoche (L-Bit)

#![no_std]
extern crate alloc;

pub mod time_format;
pub mod timer_configuration;
pub mod timer_configurations;

pub use time_format::{render_millis, render_format, DateTimeValue};
pub use timer_configuration::{Timer, Timer6, Timer8, Timer10, TimerRef, TimerConfigurationError};
pub use timer_configurations::{TimerConfigurations, TimerConfigurationsError};

#[cfg(feature = "encoder")]
pub mod encoder {
    pub use crate::time_format::encoder::*;
    pub use crate::timer_configuration::encoder::*;
    pub use crate::timer_configurations::encoder as configurations_encoder;
}
