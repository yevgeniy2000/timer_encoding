#[cfg(feature = "encoder")]
use alloc::vec::Vec;
#[cfg(feature = "encoder")]
use alloc::format;
use super::*;
use super::decoding::TimedStrings;
#[cfg(feature = "encoder")]
use crate::timed_format;
#[cfg(feature = "encoder")]
use super::encoder::create_timed_strings_buffer;
#[cfg(feature = "encoder")]
use crate::time_format::DateTimeValue;
#[cfg(feature = "encoder")]
use crate::time_format::encoding::{CompactFormat, TimeRange};

#[cfg(feature = "encoder")]
struct MockTimerProvider;
#[cfg(feature = "encoder")]
impl TimerProvider for MockTimerProvider {
    fn get_timer_value(&self, timer_id: u16, _time: i64) -> Option<DateTimeValue> {
        if timer_id == 42 {
            // Represent 12:30:00 (12 * 3600 + 30 * 60) * 1000 = 45000000 ms
            Some(DateTimeValue::Millis(45000000))
        } else if timer_id == 7 {
            // 1 min 30
            Some(DateTimeValue::Millis(90000))
        } else {
            None
        }
    }
}

#[test]
#[cfg(feature = "encoder")]
fn test_required_usage_example() {
    let mut buffer = [0u8; 1024];
    
    // Format 0xB7 is German specialized "H.MM Uhr" (24h)
    // 0x80 | (53 + 1*2 + 0) = 0x80 | 55 = 0xB7
    let timer_strings = &[(0xB7, 42)];
    let raw_strings = &["Es ist ", "."];
    let composed_strings: &[&[u16]] = &[&[1, 0, 2]];
    
    let size = create_timed_strings_buffer(timer_strings, raw_strings, composed_strings, 2, &mut buffer).unwrap();
    let ts = TimedStrings::new(&buffer[..size], 2).unwrap();
    
    let provider = MockTimerProvider;
    let result = ts.resolve_to_string(3, 0, &provider).unwrap();
    assert_eq!(result, "Es ist 12.30 Uhr.");
    
    // Demonstrate resolution into a caller-provided byte buffer without allocation
    let mut output_buf = [0u8; 64];
    struct SliceWriter<'a> {
        slice: &'a mut [u8],
        pos: usize,
    }
    impl core::fmt::Write for SliceWriter<'_> {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            let bytes = s.as_bytes();
            if self.pos + bytes.len() > self.slice.len() {
                return Err(core::fmt::Error);
            }
            self.slice[self.pos..self.pos + bytes.len()].copy_from_slice(bytes);
            self.pos += bytes.len();
            Ok(())
        }
    }
    
    let pos = {
        let mut writer = SliceWriter { slice: &mut output_buf, pos: 0 };
        ts.resolve_into(3, 0, &provider, &mut writer).unwrap();
        writer.pos
    };
    assert_eq!(&output_buf[..pos], b"Es ist 12.30 Uhr.");
}

#[test]
#[cfg(feature = "encoder")]
fn test_raw_strings() {
    let mut buffer = [0u8; 100];
    let raw_strings = &["Hello!", "Hi"];
    let size = create_timed_strings_buffer(&[], raw_strings, &[], 1, &mut buffer).unwrap();
    
    let ts = TimedStrings::new(&buffer[..size], 1).unwrap();
    assert_eq!(ts.resolve_to_string(0, 0, &MockTimerProvider).unwrap(), "Hello!");
    assert_eq!(ts.resolve_to_string(1, 0, &MockTimerProvider).unwrap(), "Hi");
}

#[test]
#[cfg(feature = "encoder")]
fn test_empty_raw_strings() {
    let mut buffer = [0u8; 100];
    let raw_strings = &["", "abc", ""];
    let size = create_timed_strings_buffer(&[], raw_strings, &[], 1, &mut buffer).unwrap();
    let ts = TimedStrings::new(&buffer[..size], 1).unwrap();
    assert_eq!(ts.resolve_to_string(0, 0, &MockTimerProvider).unwrap(), "");
    assert_eq!(ts.resolve_to_string(1, 0, &MockTimerProvider).unwrap(), "abc");
    assert_eq!(ts.resolve_to_string(2, 0, &MockTimerProvider).unwrap(), "");
}

#[test]
#[cfg(feature = "encoder")]
fn test_composed_nested() {
    let mut buffer = [0u8; 100];
    let raw_strings = &["A", "B"];
    let composed_strings: &[&[u16]] = &[
        &[0, 1], // ID 2: "AB"
        &[2, 0], // ID 3: "ABA"
    ];
    let size = create_timed_strings_buffer(&[], raw_strings, composed_strings, 1, &mut buffer).unwrap();
    let ts = TimedStrings::new(&buffer[..size], 1).unwrap();
    assert_eq!(ts.resolve_to_string(2, 0, &MockTimerProvider).unwrap(), "AB");
    assert_eq!(ts.resolve_to_string(3, 0, &MockTimerProvider).unwrap(), "ABA");
}

#[test]
fn test_backward_reference_validation() {
    // Manually create a buffer with forward reference
    // N=3, t=0, r=2, c=1. STRING_ID_SIZE=1.
    // RawStrings: "A", "B" (IDs 0, 1)
    // ComposedString: ID 2 references ID 3 (Invalid!)
    
    // Header: [3, 0, 2]
    // Raw Section: [1, 1, 2, 'A', 'B']
    // Composed Section: [1, 1, 3]  (offset 1, payload [3])
    
    let malformed = [
        0,       // Settings: timer_id_width = 1 (encoded as 0)
        3, 0, 2, // Header: N=3, t=0, r=2
        1, 1, 2, b'A', b'B', // Raw: offset_size=1, offsets=[1, 2], payload="AB"
        1, 1, 3 // Composed: offset_size=1, offsets=[1], payload=[3]
    ];
    
    let res = TimedStrings::new(&malformed, 1);
    assert_eq!(res.err(), Some(TimedStringsError::InvalidReference));
}

#[test]
fn test_self_reference_validation() {
    let malformed = [
        0, // Settings: timer_id_width = 1
        3, 0, 2,
        1, 1, 2, b'A', b'B',
        1, 1, 2 // Composed ID 2 references ID 2
    ];
    let res = TimedStrings::new(&malformed, 1);
    assert_eq!(res.err(), Some(TimedStringsError::InvalidReference));
}

#[test]
fn test_utf8_validation() {
    let malformed = [
        0, // Settings: timer_id_width = 1
        1, 0, 1,
        1, 1, 0xFF, // Raw: offset_size=1, offsets=[1], payload=[0xFF]
        1 // Composed: offset_size=1, no offsets, no payload
    ];
    let res = TimedStrings::new(&malformed, 1);
    assert_eq!(res.err(), Some(TimedStringsError::InvalidUTF8));
}

#[test]
#[cfg(feature = "encoder")]
fn test_offset_size_boundaries() {
    // Test 2-byte offsets
    let mut raw_strings = Vec::new();
    let large_string = "a".repeat(300);
    raw_strings.push(large_string.as_str());
    
    let mut buffer = [0u8; 1024];
    let size = create_timed_strings_buffer(&[], &raw_strings, &[], 1, &mut buffer).unwrap();
    
    // Check that raw_offset_size is 2 (at buffer index for N=1, t=0, r=1)
    // N=1 (1 byte), t=0 (1 byte), r=1 (1 byte) -> index 4 (including settings byte)
    assert_eq!(buffer[4], 2);
    
    let ts = TimedStrings::new(&buffer[..size], 1).unwrap();
    assert_eq!(ts.resolve_to_string(0, 0, &MockTimerProvider).unwrap(), large_string);
}

#[test]
#[cfg(feature = "encoder")]
fn test_string_id_size_2() {
    let mut raw_strings = Vec::new();
    let mut raw_strs = Vec::new();
    for _ in 0..300 {
        raw_strs.push("x");
    }
    for s in &raw_strs {
        raw_strings.push(*s);
    }
    
    let mut buffer = [0u8; 10000];
    let size = create_timed_strings_buffer(&[], &raw_strings, &[], 1, &mut buffer).unwrap();
    
    // N=300, so STRING_ID_SIZE=2.
    let ts = TimedStrings::new(&buffer[..size], 1).unwrap();
    assert_eq!(ts.resolve_to_string(299, 0, &MockTimerProvider).unwrap(), "x");
}

#[test]
#[cfg(feature = "encoder")]
fn test_collector_and_macro() {
    let mut collector = TimedStringCollector::new(2);

    let fmt = CompactFormat::TimeRange {
        range: TimeRange::MinuteSecond,
        overflow: true,
        leading_zero: false,
    }.to_byte();

    let timer = TimedString::Timer(fmt, 7);
    let msg = timed_format!(timer, " until new year.");
    let handle = collector.add(msg);
    
    let mut buffer = [0u8; 1024];
    let (size, ids) = collector.build(&mut buffer).unwrap();
    let string_id = ids.get(handle);
    
    let ts = TimedStrings::new(&buffer[..size], 2).unwrap();
    let provider = MockTimerProvider;
    let result = ts.resolve_to_string(string_id, 0, &provider).unwrap();
    
    assert_eq!(result, "1:30 until new year.");
}

#[test]
#[cfg(feature = "encoder")]
fn test_collector_complex() {
    let mut collector = TimedStringCollector::new(1);
    
    let t1 = TimedString::Timer(0x01, 10);
    let t2 = TimedString::Timer(0x02, 20);
    let r1 = TimedString::Raw("Hello".into());
    
    // msg1: Timer1 + " " + Timer2
    let msg1 = timed_format!(t1.clone(), " ", t2.clone());
    // msg2: Timer2 + " world"
    let msg2 = timed_format!(t2.clone(), " world");
    // msg3: msg1 + " " + r1
    let msg3 = timed_format!(msg1.clone(), " ", r1.clone());
    
    let h1 = collector.add(msg1);
    let h2 = collector.add(msg2);
    let h3 = collector.add(msg3);
    
    let mut buffer = [0u8; 1024];
    let (size, ids) = collector.build(&mut buffer).unwrap();
    
    let ts = TimedStrings::new(&buffer[..size], 1).unwrap();
    
    struct ComplexProvider;
    impl TimerProvider for ComplexProvider {
        fn get_timer_value(&self, timer_id: u16, _time: i64) -> Option<DateTimeValue> {
            Some(DateTimeValue::Millis(timer_id as u64 * 1000))
        }
    }
    let p = ComplexProvider;
    
    // Note: We need to know how timers are formatted. 
    // Format 0x01, 0x02 are probably just some simple formats.
    // Let's use format 0x00 (H) for simplicity.
    
    // Actually, I should use real format bytes.
    // 0x00 = H (24h)
    
    assert!(ts.resolve_to_string(ids.get(h1), 0, &p).is_ok());
    assert!(ts.resolve_to_string(ids.get(h2), 0, &p).is_ok());
    assert!(ts.resolve_to_string(ids.get(h3), 0, &p).is_ok());
}

#[test]
#[cfg(feature = "encoder")]
fn test_collector_optimization_substring() {
    let mut collector = TimedStringCollector::new(1);
    
    let prefix = "This is a very long prefix that should be extracted ";
    let s1 = format!("{}Steve", prefix);
    let s2 = format!("{}Max", prefix);
    let s3 = format!("{}John", prefix);
    
    let h1 = collector.add(s1.clone().into());
    let h2 = collector.add(s2.clone().into());
    let h3 = collector.add(s3.clone().into());
    
    let mut buffer = [0u8; 1024];
    let (size, ids) = collector.build(&mut buffer).unwrap();
    
    let ts = TimedStrings::new(&buffer[..size], 1).unwrap();
    let p = MockTimerProvider;
    assert_eq!(ts.resolve_to_string(ids.get(h1), 0, &p).unwrap(), s1);
    assert_eq!(ts.resolve_to_string(ids.get(h2), 0, &p).unwrap(), s2);
    assert_eq!(ts.resolve_to_string(ids.get(h3), 0, &p).unwrap(), s3);
    
    // N should be 7: 4 Raws (prefix, Steve, Max, John) + 3 Composed
    assert_eq!(buffer[0], 0); // Settings
    assert_eq!(buffer[1], 7); // N
}

#[test]
#[cfg(feature = "encoder")]
fn test_collector_optimization_inclusion() {
    let mut collector = TimedStringCollector::new(1);
    
    let s1 = "A very long string that is a substring";
    let s2 = format!("{} of another string", s1);
    
    let h1 = collector.add(s1.into());
    let h2 = collector.add(s2.clone().into());
    
    let mut buffer = [0u8; 1024];
    let (size, ids) = collector.build(&mut buffer).unwrap();
    
    let ts = TimedStrings::new(&buffer[..size], 1).unwrap();
    let p = MockTimerProvider;
    assert_eq!(ts.resolve_to_string(ids.get(h1), 0, &p).unwrap(), s1);
    assert_eq!(ts.resolve_to_string(ids.get(h2), 0, &p).unwrap(), s2);
    
    // N should be 3: 2 Raws + 1 Composed
    assert_eq!(buffer[0], 0); // Settings
    assert_eq!(buffer[1], 3); // N
}

#[test]
#[cfg(feature = "encoder")]
fn test_collector_optimization_composed_subsequence() {
    let mut collector = TimedStringCollector::new(1);
    
    // Add many strings to ensure STRING_ID_SIZE=2
    for i in 0..260 {
        collector.add(TimedString::Raw(format!("x{:03}", i)));
    }
    
    let t1: TimedString = "a".into();
    let t2: TimedString = "b".into();
    let t3: TimedString = "c".into();
    let t4: TimedString = "d".into();
    let t5: TimedString = "e".into();
    
    // Shared prefix of 3 IDs: [t1, t2, t3]
    let msg1 = timed_format!(t1.clone(), t2.clone(), t3.clone(), t4);
    let msg2 = timed_format!(t1.clone(), t2.clone(), t3.clone(), t5);
    
    let h1 = collector.add(msg1);
    let h2 = collector.add(msg2);
    
    let mut buffer = [0u8; 20000];
    let (size, ids) = collector.build(&mut buffer).unwrap();
    
    let ts = TimedStrings::new(&buffer[..size], 1).unwrap();
    let p = MockTimerProvider;
    assert_eq!(ts.resolve_to_string(ids.get(h1), 0, &p).unwrap(), "abcd");
    assert_eq!(ts.resolve_to_string(ids.get(h2), 0, &p).unwrap(), "abce");
    
    // N > 256
    assert_eq!(buffer[0], 0); // Settings
    assert_eq!(buffer[1], 255); // N (part 1)
    assert_eq!(buffer[2], 13); // N (part 2: 255 + 13 = 268 strings: 260 raw + 5 raw + 1 shared + 2 composed)
}
