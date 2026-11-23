#[cfg(test)]
mod tests {
    #[cfg(feature = "encoder")]
    use crate::time_format::encoding::{CompactFormat, DateNamedKind, DateNumericKind, Stunde12Kind, TimeRange, TimeSuffix};
    use crate::time_format::renderer::DateTimeValue;

    struct FixedBuffer {
        data: [u8; 128],
        pos: usize,
    }
    
    impl FixedBuffer {
        fn new() -> Self {
            FixedBuffer { data: [0; 128], pos: 0 }
        }
        fn as_str(&self) -> &str {
            core::str::from_utf8(&self.data[..self.pos]).unwrap()
        }
    }
    
    impl core::fmt::Write for FixedBuffer {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            let bytes = s.as_bytes();
            if self.pos + bytes.len() <= self.data.len() {
                self.data[self.pos..self.pos + bytes.len()].copy_from_slice(bytes);
                self.pos += bytes.len();
                Ok(())
            } else {
                Err(core::fmt::Error)
            }
        }
    }

    fn format_millis_to_str(millis: u64, format_byte: u8, buf: &mut FixedBuffer) -> &str {
        buf.pos = 0;
        crate::time_format::render_millis(millis, format_byte, buf).unwrap();
        buf.as_str()
    }

    fn format_to_str(value: DateTimeValue, format_byte: u8, buf: &mut FixedBuffer) -> &str {
        buf.pos = 0;
        crate::time_format::render_format(value, format_byte, buf).unwrap();
        buf.as_str()
    }

    #[test]
    fn test_render_date_basic() {
        let mut buf = FixedBuffer::new();
        let val = DateTimeValue::Date { year: 2026, month: 10, day: 13 };
        // 0xC0: YYYY-MM-DD (11000000)
        assert_eq!(format_to_str(val, 0xC0, &mut buf), "2026-10-13");
    }

    #[test]
    fn test_render_basic() {
        let mut buf = FixedBuffer::new();
        // 0x05: HourMinute, LeadingZero (RRRRR=1, O=0, L=1) -> 00000101
        assert_eq!(format_millis_to_str(3660000, 0x05, &mut buf), "01:01");
    }

    #[test]
    #[cfg(feature = "encoder")]
    fn test_time_ranges() {
        let mut buf = FixedBuffer::new();
        let val = 3661000 + 123; // 1h 1m 1s 123ms
        
        let fmt1 = CompactFormat::TimeRange {
            range: TimeRange::HourSecond,
            overflow: false,
            leading_zero: true,
        }.to_byte();
        assert_eq!(format_millis_to_str(val, fmt1, &mut buf), "01:01:01");
        
        let val2 = 65000 + 456;
        let fmt2 = CompactFormat::TimeRange {
            range: TimeRange::MinuteMilliPoint,
            overflow: true,
            leading_zero: false,
        }.to_byte();
        assert_eq!(format_millis_to_str(val2, fmt2, &mut buf), "1:05.456");
    }

    #[test]
    #[cfg(feature = "encoder")]
    fn test_stunde12() {
        let mut buf = FixedBuffer::new();
        let val_pm = DateTimeValue::Millis(3600000 * 13 + 60000 * 5); // 13:05 -> 1:05 PM
        let fmt = CompactFormat::TimeStunde12 {
            kind: Stunde12Kind::HourMinute,
            suffix: TimeSuffix::UpperPM,
            leading_zero: false,
        }.to_byte();
        assert_eq!(format_to_str(val_pm, fmt, &mut buf), "1:05 PM");
    }

    #[test]
    #[cfg(feature = "encoder")]
    fn test_dates_numeric() {
        let mut buf = FixedBuffer::new();
        let val = DateTimeValue::Date { year: 2026, month: 10, day: 13 };
        let fmt1 = CompactFormat::DateNumeric(DateNumericKind::YearMonthDay).to_byte();
        assert_eq!(format_to_str(val, fmt1, &mut buf), "2026-10-13");
    }

    #[test]
    #[cfg(feature = "encoder")]
    fn test_dates_named_german() {
        let mut buf = FixedBuffer::new();
        let val = DateTimeValue::Date { year: 2026, month: 10, day: 13 }; // Tuesday
        let fmt = CompactFormat::DateNamed {
            kind: DateNamedKind::WdayDayMonthYear,
            english: false,
            long_names: true,
        }.to_byte();
        assert_eq!(format_to_str(val, fmt, &mut buf), "Dienstag, 13. Oktober 2026");
        
        let fmt_short = CompactFormat::DateNamed {
            kind: DateNamedKind::WdayDayMonthYear,
            english: false,
            long_names: false,
        }.to_byte();
        assert_eq!(format_to_str(val, fmt_short, &mut buf), "Di., 13. Okt. 2026");
    }

    #[test]
    #[cfg(feature = "encoder")]
    fn test_iso_week() {
        let mut buf = FixedBuffer::new();
        let val = DateTimeValue::Date { year: 2026, month: 1, day: 1 };
        let fmt = CompactFormat::DateWeek { leading_zero: true }.to_byte();
        assert_eq!(format_to_str(val, fmt, &mut buf), "01");
    }

    #[test]
    #[cfg(feature = "encoder")]
    fn test_symmetry() {
        for b in 0..=255 {
            if let Some(fmt) = CompactFormat::from_byte(b) {
                assert_eq!(fmt.to_byte(), b, "Symmetry failed for byte 0x{:02x}", b);
            }
        }
    }

    #[cfg(feature = "encoder")]
    #[test]
    fn test_encoder_api() {
        use crate::time_format::encoder;
        let mut buf = FixedBuffer::new();
        let val = 3661000; // 01:01:01
        
        let fmt = encoder::hour_minute(false, true);
        assert_eq!(format_millis_to_str(val, fmt, &mut buf), "01:01");
        
        let fmt2 = encoder::hour_colon_minute_uhr(true);
        assert_eq!(format_millis_to_str(val, fmt2, &mut buf), "01:01 Uhr");
        
        let fmt3 = encoder::german_day_month_year(true);
        let date_val = DateTimeValue::Date { year: 2026, month: 10, day: 13 };
        assert_eq!(format_to_str(date_val, fmt3, &mut buf), "13. Oktober 2026");
    }
}
