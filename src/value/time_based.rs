use alloc::vec::Vec;
use super::interpolation::{TimingFunction, ColorInterpolationSpace, interpolate_color, interpolate_i16, interpolate_angle};
use super::color::Color;
use super::position::Position;
use super::angle::Angle;
use super::error::ValueError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keyframe<T> {
    pub time_ms: u32,
    pub value: T,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PositionSegment {
    pub timing: TimingFunction,
}

impl PositionSegment {
    pub fn decode(byte: u8) -> Self {
        let timing_bits = byte & 0x07;
        let timing = match timing_bits {
            0 => TimingFunction::Linear,
            1 => TimingFunction::EaseIn,
            2 => TimingFunction::EaseOut,
            3 => TimingFunction::EaseInOut,
            4 => TimingFunction::Step,
            _ => TimingFunction::Linear,
        };
        Self { timing }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorSegment {
    pub timing: TimingFunction,
    pub color_space: ColorInterpolationSpace,
}

impl ColorSegment {
    pub fn decode(byte: u8) -> Self {
        let timing_bits = byte & 0x07;
        let space_bits = (byte >> 3) & 0x03;

        let timing = match timing_bits {
            0 => TimingFunction::Linear,
            1 => TimingFunction::EaseIn,
            2 => TimingFunction::EaseOut,
            3 => TimingFunction::EaseInOut,
            4 => TimingFunction::Step,
            _ => TimingFunction::Linear, // Default for unknown bits
        };

        let color_space = match space_bits {
            0 => ColorInterpolationSpace::Rgb,
            1 => ColorInterpolationSpace::Hsl,
            2 => ColorInterpolationSpace::Lab,
            _ => ColorInterpolationSpace::Lab, // Default Lab for unknown bits
        };

        Self { timing, color_space }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AngleSegment {
    pub timing: TimingFunction,
    pub clockwise: bool,
}

impl AngleSegment {
    pub fn decode(byte: u8) -> Self {
        let timing_bits = byte & 0x07;
        let direction_bit = (byte >> 3) & 0x01;
        let timing = match timing_bits {
            0 => TimingFunction::Linear,
            1 => TimingFunction::EaseIn,
            2 => TimingFunction::EaseOut,
            3 => TimingFunction::EaseInOut,
            4 => TimingFunction::Step,
            _ => TimingFunction::Linear,
        };
        let clockwise = direction_bit != 0;
        Self { timing, clockwise }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeBasedValue<T, S> {
    pub period_ms: u32,
    pub offset_ms: u32,
    pub keyframes: Vec<Keyframe<T>>,
    pub segments: Vec<S>,
}

impl<T, S> TimeBasedValue<T, S> {
    pub fn validate(&self) -> Result<(), ValueError> {
        if self.keyframes.is_empty() {
            return Err(ValueError::ValidationErr("At least one keyframe required"));
        }
        if self.period_ms == 0 {
            return Err(ValueError::ValidationErr("Period must be greater than zero for time-based values"));
        }
        for i in 0..self.keyframes.len() {
            if self.keyframes[i].time_ms > self.period_ms {
                return Err(ValueError::ValidationErr("Keyframe time exceeds period"));
            }
            if i > 0 && self.keyframes[i].time_ms <= self.keyframes[i-1].time_ms {
                return Err(ValueError::ValidationErr("Keyframes must be strictly increasing in time"));
            }
        }
        if self.keyframes.len() > 1 && self.segments.len() != self.keyframes.len() - 1 {
            return Err(ValueError::ValidationErr("Incorrect number of segments"));
        }
        Ok(())
    }

    fn get_phase(&self, timestamp_ms: u64) -> u32 {
        let period = self.period_ms as u64;
        let offset = self.offset_ms as u64;
        (((timestamp_ms % period) + (offset % period)) % period) as u32
    }
}

pub type TimeBasedColorValue = TimeBasedValue<Color, ColorSegment>;
pub type TimeBasedPositionValue = TimeBasedValue<Position, PositionSegment>;
pub type TimeBasedAngleValue = TimeBasedValue<Angle, AngleSegment>;

impl TimeBasedColorValue {
    pub fn evaluate(&self, timestamp_ms: u64) -> Color {
        if self.keyframes.is_empty() {
            return Color::new(0, 0, 0); // Should not happen if validated
        }
        if self.keyframes.len() == 1 {
            return self.keyframes[0].value;
        }

        let phase = self.get_phase(timestamp_ms);
        
        // Before first keyframe
        if phase < self.keyframes[0].time_ms {
            return self.keyframes[0].value;
        }
        // After last keyframe
        if phase >= self.keyframes.last().unwrap().time_ms {
            return self.keyframes.last().unwrap().value;
        }

        // Find segment
        for i in 0..self.keyframes.len() - 1 {
            let k1 = &self.keyframes[i];
            let k2 = &self.keyframes[i + 1];
            if phase >= k1.time_ms && phase < k2.time_ms {
                let duration = k2.time_ms - k1.time_ms;
                let elapsed = phase - k1.time_ms;
                let u = elapsed as f64 / duration as f64;
                let seg = &self.segments[i];
                let p = seg.timing.map(u);
                return interpolate_color(k1.value, k2.value, p, seg.color_space);
            }
        }

        self.keyframes.last().unwrap().value
    }
}

impl TimeBasedPositionValue {
    pub fn evaluate(&self, timestamp_ms: u64) -> Position {
        if self.keyframes.is_empty() {
            return Position::new(0, 0);
        }
        if self.keyframes.len() == 1 {
            return self.keyframes[0].value;
        }

        let phase = self.get_phase(timestamp_ms);

        if phase < self.keyframes[0].time_ms {
            return self.keyframes[0].value;
        }
        if phase >= self.keyframes.last().unwrap().time_ms {
            return self.keyframes.last().unwrap().value;
        }

        for i in 0..self.keyframes.len() - 1 {
            let k1 = &self.keyframes[i];
            let k2 = &self.keyframes[i + 1];
            if phase >= k1.time_ms && phase < k2.time_ms {
                let duration = k2.time_ms - k1.time_ms;
                let elapsed = phase - k1.time_ms;
                let u = elapsed as f64 / duration as f64;
                let seg = &self.segments[i];
                let p = seg.timing.map(u);
                let x = interpolate_i16(k1.value.x, k2.value.x, p);
                let y = interpolate_i16(k1.value.y, k2.value.y, p);
                return Position::new(x, y);
            }
        }

        self.keyframes.last().unwrap().value
    }
}

impl TimeBasedAngleValue {
    pub fn evaluate(&self, timestamp_ms: u64) -> Angle {
        if self.keyframes.is_empty() {
            return Angle::new(0);
        }
        if self.keyframes.len() == 1 {
            return self.keyframes[0].value;
        }

        let phase = self.get_phase(timestamp_ms);

        if phase < self.keyframes[0].time_ms {
            return self.keyframes[0].value;
        }
        if phase >= self.keyframes.last().unwrap().time_ms {
            return self.keyframes.last().unwrap().value;
        }

        for i in 0..self.keyframes.len() - 1 {
            let k1 = &self.keyframes[i];
            let k2 = &self.keyframes[i + 1];
            if phase >= k1.time_ms && phase < k2.time_ms {
                let duration = k2.time_ms - k1.time_ms;
                let elapsed = phase - k1.time_ms;
                let u = elapsed as f64 / duration as f64;
                let seg = &self.segments[i];
                let p = seg.timing.map(u);
                return Angle::new(interpolate_angle(k1.value.value, k2.value.value, p, seg.clockwise));
            }
        }

        self.keyframes.last().unwrap().value
    }
}
