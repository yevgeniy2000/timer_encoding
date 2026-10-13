use crate::time_format::encoding::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmPmStyle {
    None,
    Dot,   // " a.m." / " p.m."
    Upper, // " AM" / " PM"
    Lower, // " am" / " pm"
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Separator {
    Dot,
    Slash,
    Dash,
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

// --- Zeit-Formate (3.5) ---

pub fn hour(overflow: bool, leading_zero: bool) -> u8 {
    CompactFormat::TimeRange { range: TimeRange::Hour, overflow, leading_zero }.to_byte()
}

pub fn hour_minute(overflow: bool, leading_zero: bool) -> u8 {
    CompactFormat::TimeRange { range: TimeRange::HourMinute, overflow, leading_zero }.to_byte()
}

pub fn hour_second(overflow: bool, leading_zero: bool) -> u8 {
    CompactFormat::TimeRange { range: TimeRange::HourSecond, overflow, leading_zero }.to_byte()
}

pub fn hour_decisecond(overflow: bool, leading_zero: bool, comma: bool) -> u8 {
    let range = if comma { TimeRange::HourDeciComma } else { TimeRange::HourDeciPoint };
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

// --- Spezialformate (3.6) ---

pub fn hour_minute_dot(overflow: bool) -> u8 {
    CompactFormat::TimeSpecial { kind: TimeSpecialKind::HourMinuteDot, overflow }.to_byte()
}

pub fn millisecond(overflow: bool) -> u8 {
    CompactFormat::TimeSpecial { kind: TimeSpecialKind::Millisecond, overflow }.to_byte()
}

// --- 12-Stunden-Formate (3.9) ---

pub fn hour12(suffix: AmPmStyle, leading_zero: bool) -> u8 {
    CompactFormat::TimeStunde12 { kind: Stunde12Kind::Hour, suffix: suffix.into(), leading_zero }.to_byte()
}

pub fn hour12_minute(suffix: AmPmStyle, leading_zero: bool) -> u8 {
    CompactFormat::TimeStunde12 { kind: Stunde12Kind::HourMinute, suffix: suffix.into(), leading_zero }.to_byte()
}

pub fn hour12_second(suffix: AmPmStyle, leading_zero: bool) -> u8 {
    CompactFormat::TimeStunde12 { kind: Stunde12Kind::HourMinuteSecond, suffix: suffix.into(), leading_zero }.to_byte()
}

// --- 24-Stunden-Spezial (3.9) ---

pub fn hour_colon_minute_uhr(leading_zero: bool) -> u8 {
    CompactFormat::Time24hSpecial { kind: Time24hSpecialKind::HourMinuteColonUhr, leading_zero }.to_byte()
}

// --- Datum Numerisch (4.2) ---

pub fn year_month_day_iso() -> u8 {
    CompactFormat::DateNumeric(DateNumericKind::YearMonthDay).to_byte()
}

pub fn day_month_year(separator: Separator, leading_zero: bool, long_year: bool) -> u8 {
    CompactFormat::DateDMY { separator: separator.into(), leading_zero, long_year }.to_byte()
}

// --- Datum Benannt (4.3 & 4.4) ---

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

pub fn english_month(long_names: bool) -> u8 {
    CompactFormat::DateNamed { kind: DateNamedKind::Month, english: true, long_names }.to_byte()
}

pub fn english_month_day_year(long_names: bool) -> u8 {
    CompactFormat::DateNamed { kind: DateNamedKind::MonthDayYear, english: true, long_names }.to_byte()
}

pub fn english_day_month_year(long_names: bool) -> u8 {
    CompactFormat::DateNamed { kind: DateNamedKind::DayMonthYear, english: true, long_names }.to_byte()
}

pub fn calendar_week(leading_zero: bool) -> u8 {
    CompactFormat::DateWeek { leading_zero }.to_byte()
}
