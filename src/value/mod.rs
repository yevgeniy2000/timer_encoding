pub mod color;
pub mod position;
pub mod angle;
pub mod interpolation;
pub mod time_based;
pub mod decoding;
pub mod error;

#[cfg(feature = "encoder")]
pub mod encoder;

pub use color::{Color, StaticColorValue};
pub use position::{Position, StaticPositionValue};
pub use angle::{Angle, StaticAngleValue};
pub use interpolation::{TimingFunction, ColorInterpolationSpace};
pub use time_based::{Keyframe, ColorSegment, PositionSegment, AngleSegment, TimeBasedColorValue, TimeBasedPositionValue, TimeBasedAngleValue};
pub use decoding::{ColorValue, PositionValue, AngleValue};
pub use error::ValueError;

#[cfg(test)]
mod tests;
