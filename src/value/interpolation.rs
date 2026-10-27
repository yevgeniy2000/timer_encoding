use crate::value::Color;

#[cfg(not(feature = "std"))]
#[allow(dead_code)]
pub(crate) trait FloatExt {
    fn round(self) -> Self;
    fn powi(self, n: i32) -> Self;
    fn powf(self, n: Self) -> Self;
    fn abs(self) -> Self;
    fn max(self, other: Self) -> Self;
    fn min(self, other: Self) -> Self;
    fn rem_euclid(self, rhs: Self) -> Self;
}

#[cfg(not(feature = "std"))]
impl FloatExt for f64 {
    #[inline]
    fn round(self) -> Self {
        libm::round(self)
    }
    #[inline]
    fn powi(self, n: i32) -> Self {
        libm::pow(self, n as f64)
    }
    #[inline]
    fn powf(self, n: Self) -> Self {
        libm::pow(self, n)
    }
    #[inline]
    fn abs(self) -> Self {
        libm::fabs(self)
    }
    #[inline]
    fn max(self, other: Self) -> Self {
        libm::fmax(self, other)
    }
    #[inline]
    fn min(self, other: Self) -> Self {
        libm::fmin(self, other)
    }
    #[inline]
    fn rem_euclid(self, rhs: Self) -> Self {
        let r = libm::fmod(self, rhs);
        if r < 0.0 {
            if rhs > 0.0 {
                r + rhs
            } else {
                r - rhs
            }
        } else {
            r
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimingFunction {
    #[default]
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Step,
}

impl TimingFunction {
    pub fn map(&self, u: f64) -> f64 {
        let u = u.clamp(0.0, 1.0);
        match self {
            TimingFunction::Linear => u,
            TimingFunction::EaseIn => u * u,
            TimingFunction::EaseOut => 1.0 - (1.0 - u) * (1.0 - u),
            TimingFunction::EaseInOut => 3.0 * u * u - 2.0 * u * u * u,
            TimingFunction::Step => if u < 1.0 { 0.0 } else { 1.0 },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorInterpolationSpace {
    Rgb,
    Hsl,
    #[default]
    Lab,
}

pub fn interpolate_scalar(start: f64, end: f64, p: f64) -> f64 {
    start + (end - start) * p
}

pub fn interpolate_i16(start: i16, end: i16, p: f64) -> i16 {
    let val = start as f64 + (end - start) as f64 * p;
    // Round to nearest with halfway cases away from zero
    val.round() as i16
}

pub fn interpolate_angle(start: u8, end: u8, p: f64, clockwise: bool) -> u8 {
    if clockwise {
        let d = (end as i16 - start as i16).rem_euclid(256);
        let val = start as f64 + d as f64 * p;
        val.round().rem_euclid(256.0) as u8
    } else {
        let d = (start as i16 - end as i16).rem_euclid(256);
        let val = start as f64 - d as f64 * p;
        val.round().rem_euclid(256.0) as u8
    }
}

pub fn interpolate_color(
    start: Color,
    end: Color,
    p: f64,
    space: ColorInterpolationSpace,
) -> Color {
    match space {
        ColorInterpolationSpace::Rgb => {
            let r = interpolate_scalar(start.r as f64, end.r as f64, p).round() as u8;
            let g = interpolate_scalar(start.g as f64, end.g as f64, p).round() as u8;
            let b = interpolate_scalar(start.b as f64, end.b as f64, p).round() as u8;
            Color::new(r, g, b)
        }
        ColorInterpolationSpace::Hsl => {
            interpolate_hsl(start, end, p)
        }
        ColorInterpolationSpace::Lab => {
            interpolate_lab(start, end, p)
        }
    }
}

fn interpolate_hsl(start: Color, end: Color, p: f64) -> Color {
    let (h1, s1, l1) = rgb_to_hsl(start);
    let (h2, s2, l2) = rgb_to_hsl(end);

    let is_achromatic1 = s1 < 1e-6;
    let is_achromatic2 = s2 < 1e-6;

    let h1_final = if is_achromatic1 && !is_achromatic2 { h2 } else { h1 };
    let h2_final = if is_achromatic2 && !is_achromatic1 { h1 } else { h2 };

    let mut dh = h2_final - h1_final;
    if dh > 180.0 {
        dh -= 360.0;
    } else if dh < -180.0 {
        dh += 360.0;
    }

    let h = (h1_final + dh * p).rem_euclid(360.0);
    let s = (s1 + (s2 - s1) * p).clamp(0.0, 1.0);
    let l = (l1 + (l2 - l1) * p).clamp(0.0, 1.0);

    hsl_to_rgb(h, s, l)
}

fn rgb_to_hsl(color: Color) -> (f64, f64, f64) {
    let r = color.r as f64 / 255.0;
    let g = color.g as f64 / 255.0;
    let b = color.b as f64 / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let l = (max + min) / 2.0;
    let s = if delta < 1e-9 {
        0.0
    } else {
        delta / (1.0 - (2.0 * l - 1.0).abs())
    };

    let h = if delta < 1e-9 {
        0.0
    } else if (max - r).abs() < 1e-9 {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() < 1e-9 {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };

    (h, s, l)
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> Color {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = l - c / 2.0;

    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    Color::new(
        ((r + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

fn interpolate_lab(start: Color, end: Color, p: f64) -> Color {
    let (l1, a1, b1) = rgb_to_lab(start);
    let (l2, a2, b2) = rgb_to_lab(end);

    let l = l1 + (l2 - l1) * p;
    let a = a1 + (a2 - a1) * p;
    let b = b1 + (b2 - b1) * p;

    lab_to_rgb(l, a, b)
}

fn rgb_to_lab(color: Color) -> (f64, f64, f64) {
    let (x, y, z) = rgb_to_xyz(color);
    xyz_to_lab(x, y, z)
}

fn lab_to_rgb(l: f64, a: f64, b: f64) -> Color {
    let (x, y, z) = lab_to_xyz(l, a, b);
    xyz_to_rgb(x, y, z)
}

fn rgb_to_xyz(color: Color) -> (f64, f64, f64) {
    let r = srgb_to_linear(color.r as f64 / 255.0);
    let g = srgb_to_linear(color.g as f64 / 255.0);
    let b = srgb_to_linear(color.b as f64 / 255.0);

    // D65 primaries
    let x = r * 0.4124564 + g * 0.3575761 + b * 0.1804375;
    let y = r * 0.2126729 + g * 0.7151522 + b * 0.0721750;
    let z = r * 0.0193339 + g * 0.1191920 + b * 0.9503041;

    (x * 100.0, y * 100.0, z * 100.0)
}

fn xyz_to_rgb(x: f64, y: f64, z: f64) -> Color {
    let x = x / 100.0;
    let y = y / 100.0;
    let z = z / 100.0;

    let r = x * 3.2404542 - y * 1.5371385 - z * 0.4985314;
    let g = -x * 0.9692660 + y * 1.8760108 + z * 0.0415560;
    let b = x * 0.0556434 - y * 0.2040259 + z * 1.0572252;

    Color::new(
        (linear_to_srgb(r) * 255.0).round().clamp(0.0, 255.0) as u8,
        (linear_to_srgb(g) * 255.0).round().clamp(0.0, 255.0) as u8,
        (linear_to_srgb(b) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

fn xyz_to_lab(x: f64, y: f64, z: f64) -> (f64, f64, f64) {
    // D65 reference white
    let x_n = 95.047;
    let y_n = 100.000;
    let z_n = 108.883;

    let f_x = lab_f(x / x_n);
    let f_y = lab_f(y / y_n);
    let f_z = lab_f(z / z_n);

    let l = 116.0 * f_y - 16.0;
    let a = 500.0 * (f_x - f_y);
    let b = 200.0 * (f_y - f_z);

    (l, a, b)
}

fn lab_to_xyz(l: f64, a: f64, b: f64) -> (f64, f64, f64) {
    let y_n = 100.000;
    let x_n = 95.047;
    let z_n = 108.883;

    let f_y = (l + 16.0) / 116.0;
    let f_x = a / 500.0 + f_y;
    let f_z = f_y - b / 200.0;

    let x = x_n * lab_f_inv(f_x);
    let y = y_n * lab_f_inv(f_y);
    let z = z_n * lab_f_inv(f_z);

    (x, y, z)
}

fn lab_f(t: f64) -> f64 {
    if t > (6.0 / 29.0f64).powi(3) {
        t.powf(1.0 / 3.0)
    } else {
        (1.0 / 3.0) * (29.0 / 6.0f64).powi(2) * t + (4.0 / 29.0)
    }
}

fn lab_f_inv(t: f64) -> f64 {
    if t > (6.0 / 29.0) {
        t.powi(3)
    } else {
        3.0 * (6.0 / 29.0f64).powi(2) * (t - 4.0 / 29.0)
    }
}

fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f64) -> f64 {
    if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}
