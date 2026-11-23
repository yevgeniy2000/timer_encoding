#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TimeRange {
    Hour,
    HourMinute,
    HourSecond,
    HourDeciPoint,
    HourDeciComma,
    HourZentiPoint,
    HourZentiComma,
    HourMilliPoint,
    HourMilliComma,
    Minute,
    MinuteSecond,
    MinuteDeciPoint,
    MinuteDeciComma,
    MinuteZentiPoint,
    MinuteZentiComma,
    MinuteMilliPoint,
    MinuteMilliComma,
    Second,
    SecondDeciPoint,
    SecondDeciComma,
    SecondZentiPoint,
    SecondZentiComma,
    SecondMilliPoint,
    SecondMilliComma,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TimeSuffix {
    None,
    DotPM,    // " a.m." / " p.m."
    UpperPM,  // " AM" / " PM"
    LowerPM,  // " am" / " pm"
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DateSeparator {
    Dot,
    Slash,
    Dash,
    Space,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CompactFormat {
    // 3.5: Range + Overflow + LeadingZero
    TimeRange {
        range: TimeRange,
        overflow: bool,
        leading_zero: bool,
    },
    // 3.6 & 3.9 (partially)
    TimeSpecial {
        kind: TimeSpecialKind,
        overflow: bool,
    },
    // 3.7
    TimeSubRange(TimeSubRangeKind),
    // 3.9
    TimeStunde12 {
        kind: Stunde12Kind,
        suffix: TimeSuffix,
        leading_zero: bool,
    },
    // 3.9 24h variants
    Time24hSpecial {
        kind: Time24hSpecialKind,
        leading_zero: bool,
    },
    // 4.2 Numeric
    DateNumeric(DateNumericKind),
    // 4.2 Tag-Monat-Jahr
    DateDMY {
        separator: DateSeparator,
        leading_zero: bool,
        long_year: bool,
    },
    // 4.3 & 4.4
    DateNamed {
        kind: DateNamedKind,
        english: bool,
        long_names: bool,
    },
    // 4.1
    DateWeek {
        leading_zero: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TimeSpecialKind {
    HourMinuteDot,
    HourMinuteSpace,
    Decisecond,
    Zentisecond,
    Millisecond,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TimeSubRangeKind {
    DeciZenti,
    DeciMilli,
    ZentiMilli,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stunde12Kind {
    Hour,                 // Stunde12
    HourMinute,           // Stunde12-Minute (H:MM)
    HourMinuteSecond,     // Stunde12-Sekunde (H:MM:SS)
    HourMinuteSecondDot,  // Stunde12.Minute.Sekunde (H.MM.SS)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Time24hSpecialKind {
    HourMinuteDot,        // Stunde.Minute
    HourMinuteDotUhr,     // Stunde.Minute Uhr
    HourMinuteColonUhr,    // Stunde:Minute Uhr
    HourMinSecDot,        // Stunde.Minute.Sekunde
    HourMinSecDotUhr,     // Stunde.Minute.Sekunde Uhr
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DateNumericKind {
    YearMonthDay, // YYYY-MM-DD
    YearMonth,    // YYYY-MM
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DateNamedKind {
    Month,
    DayMonthYear,
    DayMonth,
    MonthYear,
    WdayDayMonthYear,
    WdayDayMonth,
    // English only
    MonthDay,
    MonthDayYear,
    WdayMonthDay,
    WdayMonthDayYear,
}

impl CompactFormat {
    pub fn from_byte(b: u8) -> Option<Self> {
        if b & 0x80 == 0 {
            // Time Group A (0RRRRROL)
            let range_idx = (b >> 2) & 0x1F;
            let overflow = (b & 0x02) != 0;
            let leading_zero = (b & 0x01) != 0;

            let range = match range_idx {
                0 => TimeRange::Hour,
                1 => TimeRange::HourMinute,
                2 => TimeRange::HourSecond,
                3 => TimeRange::HourDeciPoint,
                4 => TimeRange::HourDeciComma,
                5 => TimeRange::HourZentiPoint,
                6 => TimeRange::HourZentiComma,
                7 => TimeRange::HourMilliPoint,
                8 => TimeRange::HourMilliComma,
                9 => TimeRange::Minute,
                10 => TimeRange::MinuteSecond,
                11 => TimeRange::MinuteDeciPoint,
                12 => TimeRange::MinuteDeciComma,
                13 => TimeRange::MinuteZentiPoint,
                14 => TimeRange::MinuteZentiComma,
                15 => TimeRange::MinuteMilliPoint,
                16 => TimeRange::MinuteMilliComma,
                17 => TimeRange::Second,
                18 => TimeRange::SecondDeciPoint,
                19 => TimeRange::SecondDeciComma,
                20 => TimeRange::SecondZentiPoint,
                21 => TimeRange::SecondZentiComma,
                22 => TimeRange::SecondMilliPoint,
                23 => TimeRange::SecondMilliComma,
                _ => return None,
            };
            Some(CompactFormat::TimeRange { range, overflow, leading_zero })
        } else if (b & 0x40) == 0 {
            // Time Group B (10XXXXXX)
            let x = b & 0x3F;
            match x {
                0..=9 => {
                    let kind = match x / 2 {
                        0 => TimeSpecialKind::HourMinuteDot,
                        1 => TimeSpecialKind::HourMinuteSpace,
                        2 => TimeSpecialKind::Decisecond,
                        3 => TimeSpecialKind::Zentisecond,
                        4 => TimeSpecialKind::Millisecond,
                        _ => unreachable!(),
                    };
                    Some(CompactFormat::TimeSpecial { kind, overflow: (x % 2 != 0) })
                }
                10..=12 => {
                    let kind = match x {
                        10 => TimeSubRangeKind::DeciZenti,
                        11 => TimeSubRangeKind::DeciMilli,
                        12 => TimeSubRangeKind::ZentiMilli,
                        _ => unreachable!(),
                    };
                    Some(CompactFormat::TimeSubRange(kind))
                }
                13..=52 => {
                    // Stunde12 with AMPM: 5 formats * 4 suffixes * 2 L
                    let offset = x - 13;
                    let format_idx = offset / 8; 
                    let suffix_idx = (offset / 2) % 4;
                    let leading_zero = (offset % 2) != 0;

                    let kind = match format_idx {
                        0 => Stunde12Kind::Hour,
                        1 => Stunde12Kind::HourMinute,
                        2 => Stunde12Kind::HourMinuteSecond,
                        3 => Stunde12Kind::HourMinuteSecondDot,
                        _ => return None,
                    };
                    let suffix = match suffix_idx {
                        0 => TimeSuffix::None,
                        1 => TimeSuffix::DotPM,
                        2 => TimeSuffix::UpperPM,
                        3 => TimeSuffix::LowerPM,
                        _ => unreachable!(),
                    };
                    Some(CompactFormat::TimeStunde12 { kind, suffix, leading_zero })
                }
                53..=62 => {
                    // Stunde12 L only (24h variants from 3.9)
                    let offset = x - 53;
                    let kind_idx = offset / 2;
                    let leading_zero = (offset % 2) != 0;
                    let kind = match kind_idx {
                        0 => Time24hSpecialKind::HourMinuteDot,
                        1 => Time24hSpecialKind::HourMinuteDotUhr,
                        2 => Time24hSpecialKind::HourMinuteColonUhr,
                        3 => Time24hSpecialKind::HourMinSecDot,
                        4 => Time24hSpecialKind::HourMinSecDotUhr,
                        _ => unreachable!(),
                    };
                    Some(CompactFormat::Time24hSpecial { kind, leading_zero })
                }
                _ => None,
            }
        } else {
            // Date Group (11XXXXXX)
            let x = b & 0x3F;
            match x {
                0..=1 => {
                    let kind = if x == 0 { DateNumericKind::YearMonthDay } else { DateNumericKind::YearMonth };
                    Some(CompactFormat::DateNumeric(kind))
                }
                2..=17 => {
                    let offset = x - 2;
                    let sep_idx = (offset >> 2) & 0x03;
                    let leading_zero = (offset & 0x02) != 0;
                    let long_year = (offset & 0x01) != 0;
                    let separator = match sep_idx {
                        0 => DateSeparator::Dot,
                        1 => DateSeparator::Slash,
                        2 => DateSeparator::Dash,
                        3 => DateSeparator::Space,
                        _ => unreachable!(),
                    };
                    Some(CompactFormat::DateDMY { separator, leading_zero, long_year })
                }
                18..=29 => {
                    // German: 6 formats * 2 length
                    let offset = x - 18;
                    let kind_idx = offset / 2;
                    let long_names = (offset % 2) != 0;
                    let kind = match kind_idx {
                        0 => DateNamedKind::Month,
                        1 => DateNamedKind::DayMonthYear,
                        2 => DateNamedKind::DayMonth,
                        3 => DateNamedKind::MonthYear,
                        4 => DateNamedKind::WdayDayMonthYear,
                        5 => DateNamedKind::WdayDayMonth,
                        _ => unreachable!(),
                    };
                    Some(CompactFormat::DateNamed { kind, english: false, long_names })
                }
                30..=49 => {
                    // English: 10 formats * 2 length
                    let offset = x - 30;
                    let kind_idx = offset / 2;
                    let long_names = (offset % 2) != 0;
                    let kind = match kind_idx {
                        0 => DateNamedKind::Month,
                        1 => DateNamedKind::DayMonthYear,
                        2 => DateNamedKind::DayMonth,
                        3 => DateNamedKind::MonthYear,
                        4 => DateNamedKind::MonthDay,
                        5 => DateNamedKind::MonthDayYear,
                        6 => DateNamedKind::WdayDayMonth,
                        7 => DateNamedKind::WdayMonthDay,
                        8 => DateNamedKind::WdayDayMonthYear,
                        9 => DateNamedKind::WdayMonthDayYear,
                        _ => unreachable!(),
                    };
                    Some(CompactFormat::DateNamed { kind, english: true, long_names })
                }
                50..=51 => {
                    Some(CompactFormat::DateWeek { leading_zero: (x % 2 != 0) })
                }
                _ => None,
            }
        }
    }

    #[cfg(feature = "encoder")]
    pub fn to_byte(&self) -> u8 {
        match self {
            CompactFormat::TimeRange { range, overflow, leading_zero } => {
                let range_idx = match range {
                    TimeRange::Hour => 0,
                    TimeRange::HourMinute => 1,
                    TimeRange::HourSecond => 2,
                    TimeRange::HourDeciPoint => 3,
                    TimeRange::HourDeciComma => 4,
                    TimeRange::HourZentiPoint => 5,
                    TimeRange::HourZentiComma => 6,
                    TimeRange::HourMilliPoint => 7,
                    TimeRange::HourMilliComma => 8,
                    TimeRange::Minute => 9,
                    TimeRange::MinuteSecond => 10,
                    TimeRange::MinuteDeciPoint => 11,
                    TimeRange::MinuteDeciComma => 12,
                    TimeRange::MinuteZentiPoint => 13,
                    TimeRange::MinuteZentiComma => 14,
                    TimeRange::MinuteMilliPoint => 15,
                    TimeRange::MinuteMilliComma => 16,
                    TimeRange::Second => 17,
                    TimeRange::SecondDeciPoint => 18,
                    TimeRange::SecondDeciComma => 19,
                    TimeRange::SecondZentiPoint => 20,
                    TimeRange::SecondZentiComma => 21,
                    TimeRange::SecondMilliPoint => 22,
                    TimeRange::SecondMilliComma => 23,
                };
                (range_idx << 2) | ((*overflow as u8) << 1) | (*leading_zero as u8)
            }
            CompactFormat::TimeSpecial { kind, overflow } => {
                let kind_idx = match kind {
                    TimeSpecialKind::HourMinuteDot => 0,
                    TimeSpecialKind::HourMinuteSpace => 1,
                    TimeSpecialKind::Decisecond => 2,
                    TimeSpecialKind::Zentisecond => 3,
                    TimeSpecialKind::Millisecond => 4,
                };
                0x80 | (kind_idx * 2 + (*overflow as u8))
            }
            CompactFormat::TimeSubRange(kind) => {
                let x = match kind {
                    TimeSubRangeKind::DeciZenti => 10,
                    TimeSubRangeKind::DeciMilli => 11,
                    TimeSubRangeKind::ZentiMilli => 12,
                };
                0x80 | x
            }
            CompactFormat::TimeStunde12 { kind, suffix, leading_zero } => {
                let format_idx = match kind {
                    Stunde12Kind::Hour => 0,
                    Stunde12Kind::HourMinute => 1,
                    Stunde12Kind::HourMinuteSecond => 2,
                    Stunde12Kind::HourMinuteSecondDot => 3,
                };
                let suffix_idx = match suffix {
                    TimeSuffix::None => 0,
                    TimeSuffix::DotPM => 1,
                    TimeSuffix::UpperPM => 2,
                    TimeSuffix::LowerPM => 3,
                };
                0x80 | (13 + format_idx * 8 + suffix_idx * 2 + (*leading_zero as u8))
            }
            CompactFormat::Time24hSpecial { kind, leading_zero } => {
                let kind_idx = match kind {
                    Time24hSpecialKind::HourMinuteDot => 0,
                    Time24hSpecialKind::HourMinuteDotUhr => 1,
                    Time24hSpecialKind::HourMinuteColonUhr => 2,
                    Time24hSpecialKind::HourMinSecDot => 3,
                    Time24hSpecialKind::HourMinSecDotUhr => 4,
                };
                0x80 | (53 + kind_idx * 2 + (*leading_zero as u8))
            }
            CompactFormat::DateNumeric(kind) => {
                let x = match kind {
                    DateNumericKind::YearMonthDay => 0,
                    DateNumericKind::YearMonth => 1,
                };
                0xC0 | x
            }
            CompactFormat::DateDMY { separator, leading_zero, long_year } => {
                let sep_idx = match separator {
                    DateSeparator::Dot => 0,
                    DateSeparator::Slash => 1,
                    DateSeparator::Dash => 2,
                    DateSeparator::Space => 3,
                };
                0xC0 | (2 + ((sep_idx << 2) | ((*leading_zero as u8) << 1) | (*long_year as u8)))
            }
            CompactFormat::DateNamed { kind, english, long_names } => {
                if !*english {
                    let kind_idx = match kind {
                        DateNamedKind::Month => 0,
                        DateNamedKind::DayMonthYear => 1,
                        DateNamedKind::DayMonth => 2,
                        DateNamedKind::MonthYear => 3,
                        DateNamedKind::WdayDayMonthYear => 4,
                        DateNamedKind::WdayDayMonth => 5,
                        _ => 0, // Should not happen for German
                    };
                    0xC0 | (18 + kind_idx * 2 + (*long_names as u8))
                } else {
                    let kind_idx = match kind {
                        DateNamedKind::Month => 0,
                        DateNamedKind::DayMonthYear => 1,
                        DateNamedKind::DayMonth => 2,
                        DateNamedKind::MonthYear => 3,
                        DateNamedKind::MonthDay => 4,
                        DateNamedKind::MonthDayYear => 5,
                        DateNamedKind::WdayDayMonth => 6,
                        DateNamedKind::WdayMonthDay => 7,
                        DateNamedKind::WdayDayMonthYear => 8,
                        DateNamedKind::WdayMonthDayYear => 9,
                    };
                    0xC0 | (30 + kind_idx * 2 + (*long_names as u8))
                }
            }
            CompactFormat::DateWeek { leading_zero } => {
                0xC0 | (50 + (*leading_zero as u8))
            }
        }
    }
}
