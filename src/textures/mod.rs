pub mod error;
pub mod decoding;
#[cfg(feature = "encoder")]
pub mod encoder;

pub use error::TexturesError;
pub use decoding::*;

#[cfg(test)]
mod tests;
