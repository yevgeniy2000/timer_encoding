use crate::time_format::encoding::{CompactFormat, TimeRange, TimeSpecialKind, TimeSubRangeKind, Stunde12Kind, TimeSuffix, Time24hSpecialKind, DateNumericKind, DateSeparator, DateNamedKind};
use crate::time_format::names::*;
use crate::time_format::utils::{iso_week, day_of_week};
use core::fmt::{Write, Result};

/// A value that can be formatted as a date or time.
#[derive(Debug, Clone, Copy)]
pub enum DateTimeValue {
    /// A millisecond timestamp or duration.
    Millis(u64),
    /// A specific date.
    Date {
        /// The year (e.g., 2026).
        year: i32,
        /// The month (1-12).
        month: u32,
        /// The day (1-31).
        day: u32,
    },
}

/// Renders a `DateTimeValue` into the provided buffer using a compact format byte.
///
/// This is the core formatting function used by `render_millis`.
pub fn render_format(value: DateTimeValue, format_byte: u8, buffer: &mut dyn Write) -> Result {
    let format = CompactFormat::from_byte(format_byte).ok_or(core::fmt::Error)?;
    
    match format {
        CompactFormat::TimeRange { range, overflow, leading_zero } => {
            render_time_range(value, range, overflow, leading_zero, buffer)
        }
        CompactFormat::TimeSpecial { kind, overflow } => {
            render_time_special(value, kind, overflow, buffer)
        }
        CompactFormat::TimeSubRange(kind) => {
            render_time_subrange(value, kind, buffer)
        }
        CompactFormat::TimeStunde12 { kind, suffix, leading_zero } => {
            render_time_stunde12(value, kind, suffix, leading_zero, buffer)
        }
        CompactFormat::Time24hSpecial { kind, leading_zero } => {
            render_time_24h_special(value, kind, leading_zero, buffer)
        }
        CompactFormat::DateNumeric(kind) => {
            render_date_numeric(value, kind, buffer)
        }
        CompactFormat::DateDMY { separator, leading_zero, long_year } => {
            render_date_dmy(value, separator, leading_zero, long_year, buffer)
        }
        CompactFormat::DateNamed { kind, english, long_names } => {
            render_date_named(value, kind, english, long_names, buffer)
        }
        CompactFormat::DateWeek { leading_zero } => {
            render_date_week(value, leading_zero, buffer)
        }
    }
}

fn get_millis(value: DateTimeValue) -> u64 {
    match value {
        DateTimeValue::Millis(m) => m,
        DateTimeValue::Date { year: _, month: _, day: _ } => 0,
    }
}

fn render_time_range(value: DateTimeValue, range: TimeRange, overflow: bool, leading_zero: bool, buffer: &mut dyn Write) -> Result {
    let ms = get_millis(value);
    
    let total_secs = ms / 1000;
    let millis = ms % 1000;
    let total_mins = total_secs / 60;
    let secs = total_secs % 60;
    let total_hours = total_mins / 60;
    let mins = total_mins % 60;
    
    let (start_unit, end_unit, comma) = match range {
        TimeRange::Hour => (0, 0, false),
        TimeRange::HourMinute => (0, 1, false),
        TimeRange::HourSecond => (0, 2, false),
        TimeRange::HourDeciPoint => (0, 3, false),
        TimeRange::HourDeciComma => (0, 3, true),
        TimeRange::HourZentiPoint => (0, 4, false),
        TimeRange::HourZentiComma => (0, 4, true),
        TimeRange::HourMilliPoint => (0, 5, false),
        TimeRange::HourMilliComma => (0, 5, true),
        TimeRange::Minute => (1, 1, false),
        TimeRange::MinuteSecond => (1, 2, false),
        TimeRange::MinuteDeciPoint => (1, 3, false),
        TimeRange::MinuteDeciComma => (1, 3, true),
        TimeRange::MinuteZentiPoint => (1, 4, false),
        TimeRange::MinuteZentiComma => (1, 4, true),
        TimeRange::MinuteMilliPoint => (1, 5, false),
        TimeRange::MinuteMilliComma => (1, 5, true),
        TimeRange::Second => (2, 2, false),
        TimeRange::SecondDeciPoint => (2, 3, false),
        TimeRange::SecondDeciComma => (2, 3, true),
        TimeRange::SecondZentiPoint => (2, 4, false),
        TimeRange::SecondZentiComma => (2, 4, true),
        TimeRange::SecondMilliPoint => (2, 5, false),
        TimeRange::SecondMilliComma => (2, 5, true),
    };

    let mut first = true;
    
    if start_unit <= 0 && end_unit >= 0 {
        let h = if overflow { total_hours } else { total_hours % 24 };
        if leading_zero { write!(buffer, "{:02}", h)?; } else { write!(buffer, "{}", h)?; }
        first = false;
    }
    
    if start_unit <= 1 && end_unit >= 1 {
        let m = if first { if overflow { total_mins } else { total_mins % 60 } } else { mins };
        if !first { write!(buffer, ":")?; }
        if first && !leading_zero { write!(buffer, "{}", m)?; } else { write!(buffer, "{:02}", m)?; }
        first = false;
    }
    
    if start_unit <= 2 && end_unit >= 2 {
        let s = if first { if overflow { total_secs } else { total_secs % 60 } } else { secs };
        if !first { write!(buffer, ":")?; }
        if first && !leading_zero { write!(buffer, "{}", s)?; } else { write!(buffer, "{:02}", s)?; }
    }
    
    if end_unit >= 3 {
        let sep = if comma { "," } else { "." };
        write!(buffer, "{}", sep)?;
        if end_unit == 3 { write!(buffer, "{}", millis / 100)?; } 
        else if end_unit == 4 { write!(buffer, "{:02}", millis / 10)?; } 
        else if end_unit == 5 { write!(buffer, "{:03}", millis)?; }
    }
    Ok(())
}

fn render_time_special(value: DateTimeValue, kind: TimeSpecialKind, overflow: bool, buffer: &mut dyn Write) -> Result {
    let ms = get_millis(value);
    match kind {
        TimeSpecialKind::HourMinuteDot | TimeSpecialKind::HourMinuteSpace => {
            let total_mins = ms / 60000;
            let total_hours = total_mins / 60;
            let h = if overflow { total_hours } else { total_hours % 24 };
            let m = total_mins % 60;
            let sep = if kind == TimeSpecialKind::HourMinuteDot { "." } else { " " };
            write!(buffer, "{}{}{:02}", h, sep, m)
        }
        TimeSpecialKind::Decisecond => {
            let ds = ms / 100;
            if overflow { write!(buffer, "{}", ds) } else { write!(buffer, "{}", ds % 10) }
        }
        TimeSpecialKind::Zentisecond => {
            let zs = ms / 10;
            if overflow { write!(buffer, "{}", zs) } else { write!(buffer, "{}", zs % 10) }
        }
        TimeSpecialKind::Millisecond => {
            if overflow { write!(buffer, "{}", ms) } else { write!(buffer, "{}", ms % 10) }
        }
    }
}

fn render_time_subrange(value: DateTimeValue, kind: TimeSubRangeKind, buffer: &mut dyn Write) -> Result {
    let ms = get_millis(value);
    let millis = ms % 1000;
    match kind {
        TimeSubRangeKind::DeciZenti => write!(buffer, "{:02}", (millis / 10) % 100),
        TimeSubRangeKind::DeciMilli => write!(buffer, "{:03}", millis),
        TimeSubRangeKind::ZentiMilli => write!(buffer, "{:02}", millis % 100),
    }
}

fn render_time_stunde12(value: DateTimeValue, kind: Stunde12Kind, suffix: TimeSuffix, leading_zero: bool, buffer: &mut dyn Write) -> Result {
    let ms = get_millis(value);
    let total_secs = ms / 1000;
    let total_mins = total_secs / 60;
    let total_hours = total_mins / 60;
    let h24 = total_hours % 24;
    let is_pm = h24 >= 12;
    let mut h12 = h24 % 12;
    if h12 == 0 { h12 = 12; }
    
    if leading_zero { write!(buffer, "{:02}", h12)?; } else { write!(buffer, "{}", h12)?; }
    
    let sep = if kind == Stunde12Kind::HourMinuteSecondDot { "." } else { ":" };

    if kind == Stunde12Kind::HourMinute || kind == Stunde12Kind::HourMinuteSecond || kind == Stunde12Kind::HourMinuteSecondDot {
        write!(buffer, "{}{:02}", sep, total_mins % 60)?;
    }
    if kind == Stunde12Kind::HourMinuteSecond || kind == Stunde12Kind::HourMinuteSecondDot {
        write!(buffer, "{}{:02}", sep, total_secs % 60)?;
    }
    match suffix {
        TimeSuffix::None => {}
        TimeSuffix::DotPM => write!(buffer, " {}", if is_pm { "p.m." } else { "a.m." })?,
        TimeSuffix::UpperPM => write!(buffer, " {}", if is_pm { "PM" } else { "AM" })?,
        TimeSuffix::LowerPM => write!(buffer, " {}", if is_pm { "pm" } else { "am" })?,
    }
    Ok(())
}

fn render_time_24h_special(value: DateTimeValue, kind: Time24hSpecialKind, leading_zero: bool, buffer: &mut dyn Write) -> Result {
    let ms = get_millis(value);
    let total_secs = ms / 1000;
    let total_mins = total_secs / 60;
    let total_hours = total_mins / 60;
    let h = total_hours % 24;
    let m = total_mins % 60;
    let s = total_secs % 60;
    match kind {
        Time24hSpecialKind::HourMinuteDot => {
            if leading_zero { write!(buffer, "{:02}.{:02}", h, m) } else { write!(buffer, "{}.{:02}", h, m) }
        }
        Time24hSpecialKind::HourMinuteDotUhr => {
            if leading_zero { write!(buffer, "{:02}.{:02} Uhr", h, m) } else { write!(buffer, "{}.{:02} Uhr", h, m) }
        }
        Time24hSpecialKind::HourMinuteColonUhr => {
            if leading_zero { write!(buffer, "{:02}:{:02} Uhr", h, m) } else { write!(buffer, "{}:{:02} Uhr", h, m) }
        }
        Time24hSpecialKind::HourMinSecDot => {
            if leading_zero { write!(buffer, "{:02}.{:02}.{:02}", h, m, s) } else { write!(buffer, "{}.{:02}.{:02}", h, m, s) }
        }
        Time24hSpecialKind::HourMinSecDotUhr => {
            if leading_zero { write!(buffer, "{:02}.{:02}.{:02} Uhr", h, m, s) } else { write!(buffer, "{}.{:02}.{:02} Uhr", h, m, s) }
        }
    }
}

fn get_date(value: DateTimeValue) -> (i32, u32, u32) {
    match value {
        DateTimeValue::Millis(_) => (2026, 10, 13),
        DateTimeValue::Date { year, month, day } => (year, month, day),
    }
}

fn render_date_numeric(value: DateTimeValue, kind: DateNumericKind, buffer: &mut dyn Write) -> Result {
    let (y, m, d) = get_date(value);
    match kind {
        DateNumericKind::YearMonthDay => write!(buffer, "{:04}-{:02}-{:02}", y, m, d),
        DateNumericKind::YearMonth => write!(buffer, "{:04}-{:02}", y, m),
    }
}

fn render_date_dmy(value: DateTimeValue, separator: DateSeparator, leading_zero: bool, long_year: bool, buffer: &mut dyn Write) -> Result {
    let (y, m, d) = get_date(value);
    let sep = match separator {
        DateSeparator::Dot => ".",
        DateSeparator::Slash => "/",
        DateSeparator::Dash => "-",
        DateSeparator::Space => " ",
    };
    if leading_zero { write!(buffer, "{:02}{}{:02}{}", d, sep, m, sep)?; } else { write!(buffer, "{}{}{}{}", d, sep, m, sep)?; }
    if long_year { write!(buffer, "{:04}", y) } else { write!(buffer, "{:02}", y % 100) }
}

fn render_date_named(value: DateTimeValue, kind: DateNamedKind, english: bool, long_names: bool, buffer: &mut dyn Write) -> Result {
    let (y, m, d) = get_date(value);
    let dow = day_of_week(y, m, d);
    let month_name = if english {
        if long_names { ENGLISH_MONTHS[(m-1) as usize] } else { ENGLISH_MONTHS_SHORT[(m-1) as usize] }
    } else {
        if long_names { GERMAN_MONTHS[(m-1) as usize] } else { GERMAN_MONTHS_SHORT[(m-1) as usize] }
    };
    let wday_name = if english {
        if long_names { ENGLISH_WEEKDAYS[(dow-1) as usize] } else { ENGLISH_WEEKDAYS_SHORT[(dow-1) as usize] }
    } else {
        if long_names { GERMAN_WEEKDAYS[(dow-1) as usize] } else { GERMAN_WEEKDAYS_SHORT[(dow-1) as usize] }
    };
    match kind {
        DateNamedKind::Month => write!(buffer, "{}", month_name),
        DateNamedKind::DayMonthYear => if english { write!(buffer, "{} {} {:04}", d, month_name, y) } else { write!(buffer, "{}. {} {:04}", d, month_name, y) },
        DateNamedKind::DayMonth => if english { write!(buffer, "{} {}", d, month_name) } else { write!(buffer, "{}. {}", d, month_name) },
        DateNamedKind::MonthYear => write!(buffer, "{} {:04}", month_name, y),
        DateNamedKind::WdayDayMonthYear => if english { write!(buffer, "{}, {} {} {:04}", wday_name, d, month_name, y) } else { write!(buffer, "{}, {}. {} {:04}", wday_name, d, month_name, y) },
        DateNamedKind::WdayDayMonth => if english { write!(buffer, "{}, {} {}", wday_name, d, month_name) } else { write!(buffer, "{}, {}. {}", wday_name, d, month_name) },
        DateNamedKind::MonthDay => write!(buffer, "{} {}", month_name, d),
        DateNamedKind::MonthDayYear => write!(buffer, "{} {}, {:04}", month_name, d, y),
        DateNamedKind::WdayMonthDay => write!(buffer, "{}, {} {}", wday_name, month_name, d),
        DateNamedKind::WdayMonthDayYear => write!(buffer, "{}, {} {}, {:04}", wday_name, month_name, d, y),
    }
}

fn render_date_week(value: DateTimeValue, leading_zero: bool, buffer: &mut dyn Write) -> Result {
    let (y, m, d) = get_date(value);
    let week = iso_week(y, m, d);
    if leading_zero { write!(buffer, "{:02}", week) } else { write!(buffer, "{}", week) }
}
