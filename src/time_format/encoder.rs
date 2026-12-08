//! Functions for creating compact time and date format bytes.
//!
//! These functions help generate the single-byte format identifiers used by
//! the rendering functions.

use crate::time_format::encoding::{
    CompactFormat, TimeRange, TimeSpecialKind, Stunde12Kind,
    TimeSuffix, Time24hSpecialKind, DateNumericKind, DateSeparator, DateNamedKind,
};

/// Style for AM/PM suffixes in 12-hour time formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmPmStyle {
    /// No AM/PM suffix.
    None,
    /// Dotted suffix (e.g., " a.m." / " p.m.").
    Dot,
    /// Uppercase suffix (e.g., " AM" / " PM").
    Upper,
    /// Lowercase suffix (e.g., " am" / " pm").
    Lower,
}

impl From<AmPmStyle> for TimeSuffix {
    fn from(s: AmPmStyle) -> Self {
        match s {
            AmPmStyle::None => TimeSuffix::None,
            AmPmStyle::Dot => TimeSuffix::DotPM,
            AmPmStyle::Upper => TimeSuffix::UpperPM,
            AmPmStyle::Lower => TimeSuffix::LowerPM,
        }
    }
}

/// Separators used in numeric date formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Separator {
    /// Dot separator (e.g., "13.10.2026").
    Dot,
    /// Slash separator (e.g., "13/10/2026").
    Slash,
    /// Dash separator (e.g., "13-10-2026").
    Dash,
    /// Space separator (e.g., "13 10 2026").
    Space,
}

impl From<Separator> for DateSeparator {
    fn from(s: Separator) -> Self {
        match s {
            Separator::Dot => DateSeparator::Dot,
            Separator::Slash => DateSeparator::Slash,
            Separator::Dash => DateSeparator::Dash,
            Separator::Space => DateSeparator::Space,
        }
    }
}

// --- Time Formats ---

/// Creates a format byte for hour only.
pub fn hour(overflow: bool, leading_zero: bool) -> u8 {
    CompactFormat::TimeRange { range: TimeRange::Hour, overflow, leading_zero }.to_byte()
}

/// Creates a format byte for hour and minute (e.g., "HH:MM").
pub fn hour_minute(overflow: bool, leading_zero: bool) -> u8 {
    CompactFormat::TimeRange { range: TimeRange::HourMinute, overflow, leading_zero }.to_byte()
}

/// Creates a format byte for hour, minute, and second (e.g., "HH:MM:SS").
pub fn hour_second(overflow: bool, leading_zero: bool) -> u8 {
    CompactFormat::TimeRange { range: TimeRange::HourSecond, overflow, leading_zero }.to_byte()
}

pub fn hour_decisecond(overflow: bool, leading_zero: bool, comma: bool) -> u8 {
    let range = if comma { TimeRange::HourDeciComma } else { TimeRange::HourDeciPoint };
    CompactFormat::TimeRange { range, overflow, leading_zero }.to_byte()
}
pub fn minute_decisecond(overflow: bool, leading_zero: bool, comma: bool) -> u8 {
    let range = if comma { TimeRange::MinuteDeciComma } else { TimeRange::MinuteDeciPoint };
    CompactFormat::TimeRange { range, overflow, leading_zero }.to_byte()
}

pub fn hour_millisecond(overflow: bool, leading_zero: bool, comma: bool) -> u8 {
    let range = if comma { TimeRange::HourMilliComma } else { TimeRange::HourMilliPoint };
    CompactFormat::TimeRange { range, overflow, leading_zero }.to_byte()
}

pub fn minute_second(overflow: bool, leading_zero: bool) -> u8 {
    CompactFormat::TimeRange { range: TimeRange::MinuteSecond, overflow, leading_zero }.to_byte()
}

pub fn second(overflow: bool, leading_zero: bool) -> u8 {
    CompactFormat::TimeRange { range: TimeRange::Second, overflow, leading_zero }.to_byte()
}

pub fn second_millisecond(overflow: bool, leading_zero: bool, comma: bool) -> u8 {
    let range = if comma { TimeRange::SecondMilliComma } else { TimeRange::SecondMilliPoint };
    CompactFormat::TimeRange { range, overflow, leading_zero }.to_byte()
}

// --- Special Formats ---

/// Creates a format byte for hour and minute with a dot separator (e.g., "HH.MM").
pub fn hour_minute_dot(overflow: bool) -> u8 {
    CompactFormat::TimeSpecial { kind: TimeSpecialKind::HourMinuteDot, overflow }.to_byte()
}

pub fn millisecond(overflow: bool) -> u8 {
    CompactFormat::TimeSpecial { kind: TimeSpecialKind::Millisecond, overflow }.to_byte()
}

// --- 12-Hour Formats ---

/// Creates a format byte for 12-hour hour only.
pub fn hour12(suffix: AmPmStyle, leading_zero: bool) -> u8 {
    CompactFormat::TimeStunde12 { kind: Stunde12Kind::Hour, suffix: suffix.into(), leading_zero }.to_byte()
}

pub fn hour12_minute(suffix: AmPmStyle, leading_zero: bool) -> u8 {
    CompactFormat::TimeStunde12 { kind: Stunde12Kind::HourMinute, suffix: suffix.into(), leading_zero }.to_byte()
}

pub fn hour12_second(suffix: AmPmStyle, leading_zero: bool) -> u8 {
    CompactFormat::TimeStunde12 { kind: Stunde12Kind::HourMinuteSecond, suffix: suffix.into(), leading_zero }.to_byte()
}

// --- 24-Hour Special Formats ---

/// Creates a format byte for 24-hour time with " Uhr" suffix (e.g., "HH:MM Uhr").
pub fn hour_colon_minute_uhr(leading_zero: bool) -> u8 {
    CompactFormat::Time24hSpecial { kind: Time24hSpecialKind::HourMinuteColonUhr, leading_zero }.to_byte()
}

// --- Numeric Date Formats ---

/// Creates a format byte for ISO 8601 date (e.g., "YYYY-MM-DD").
pub fn year_month_day_iso() -> u8 {
    CompactFormat::DateNumeric(DateNumericKind::YearMonthDay).to_byte()
}

/// Creates a format byte for day, month, and year with a custom separator.
pub fn day_month_year(separator: Separator, leading_zero: bool, long_year: bool) -> u8 {
    CompactFormat::DateDMY { separator: separator.into(), leading_zero, long_year }.to_byte()
}

// --- Named Date Formats ---

/// Creates a format byte for German month name.
pub fn german_month(long_names: bool) -> u8 {
    CompactFormat::DateNamed { kind: DateNamedKind::Month, english: false, long_names }.to_byte()
}

pub fn german_day_month_year(long_names: bool) -> u8 {
    CompactFormat::DateNamed { kind: DateNamedKind::DayMonthYear, english: false, long_names }.to_byte()
}

pub fn german_day_month(long_names: bool) -> u8 {
    CompactFormat::DateNamed { kind: DateNamedKind::DayMonth, english: false, long_names }.to_byte()
}

pub fn german_weekday_day_month_year(long_names: bool) -> u8 {
    CompactFormat::DateNamed { kind: DateNamedKind::WdayDayMonthYear, english: false, long_names }.to_byte()
}

/// Creates a format byte for English month name.
pub fn english_month(long_names: bool) -> u8 {
    CompactFormat::DateNamed { kind: DateNamedKind::Month, english: true, long_names }.to_byte()
}

pub fn english_month_day_year(long_names: bool) -> u8 {
    CompactFormat::DateNamed { kind: DateNamedKind::MonthDayYear, english: true, long_names }.to_byte()
}

pub fn english_day_month_year(long_names: bool) -> u8 {
    CompactFormat::DateNamed { kind: DateNamedKind::DayMonthYear, english: true, long_names }.to_byte()
}

/// Creates a format byte for ISO calendar week.
pub fn calendar_week(leading_zero: bool) -> u8 {
    CompactFormat::DateWeek { leading_zero }.to_byte()
}
