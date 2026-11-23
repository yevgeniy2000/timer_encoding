use super::*;
use crate::textures::{TexturesTable};
#[cfg(feature = "encoder")]
use crate::textures::Canvas;
use alloc::vec;

#[test]
fn test_header_id_lengths() {
    let texture_table = TexturesTable { textures: vec![] };
    
    for id_len in 1..=4 {
        let mut buffer = vec![0u8; 1 + id_len + 10];
        buffer[0] = (id_len - 1) as u8;
        let starting_id = 0x12345678 & (u32::MAX >> (32 - id_len * 8));
        for i in 0..id_len {
            buffer[1 + i] = ((starting_id >> (i * 8)) & 0xFF) as u8;
        }
        // n=0, r=0
        buffer[1 + id_len] = 0; // n=0
        for i in 0..id_len {
            buffer[1 + id_len + 1 + i] = 0; // r=0
        }

        let ts = TimerSegments::new(&buffer, texture_table.textures.len() as u16, 1, 65535).unwrap();
        assert_eq!(ts.id_len, id_len);
        assert_eq!(ts.starting_id, starting_id);
    }
}

#[test]
fn test_restart_bit() {
    let texture_table = TexturesTable { textures: vec![] };
    let mut buffer = vec![0u8; 100];
    
    // Restart enabled
    buffer[0] = 0x04; // id_len=1, restart=true
    buffer[1] = 0; // starting_id
    buffer[2] = 0; // n=0
    buffer[3] = 0; // r=0
    let ts = TimerSegments::new(&buffer[..4], texture_table.textures.len() as u16, 1, 65535).unwrap();
    assert!(ts.restart);
    
    // Restart disabled
    buffer[0] = 0x00; // id_len=1, restart=false
    let ts = TimerSegments::new(&buffer[..4], texture_table.textures.len() as u16, 1, 65535).unwrap();
    assert!(!ts.restart);
    
    // Nonzero reserved bits
    buffer[0] = 0x08; // bit 3 set
    assert!(TimerSegments::new(&buffer[..4], texture_table.textures.len() as u16, 1, 65535).is_err());
}

#[test]
#[cfg(feature = "encoder")]
fn test_encoder_decoder_roundtrip() {
    let texture_table = TexturesTable { textures: vec![] };
    let mut collector = TimerSequenceCollector::new(2, 2, true);
    
    let raw1 = TimerSegment::Raw {
        duration_ms: 1000,
        canvas: Canvas { elements: vec![] },
    };
    let h1 = collector.add(raw1);
    
    let raw2 = TimerSegment::Raw {
        duration_ms: 2000,
        canvas: Canvas { elements: vec![] },
    };
    let h2 = collector.add(raw2);
    
    let comp = TimerSegment::Composed {
        repetition_count: 3,
        sequence: vec![h1, h2],
    };
    let hc = collector.add(comp);
    
    let mut buffer = vec![0u8; 1024];
    let (size, _) = collector.build(hc, &mut buffer).unwrap();
    
    let ts = TimerSegments::new(&buffer[..size], texture_table.textures.len() as u16, 2, 65535).unwrap();
    assert_eq!(ts.n, 3);
    assert_eq!(ts.r, 2);
    assert_eq!(ts.starting_id, 2); // h1=0, h2=1, hc=2
    
    assert_eq!(ts.get_duration(0).unwrap(), 1000);
    assert_eq!(ts.get_duration(1).unwrap(), 2000);
    assert_eq!(ts.get_duration(2).unwrap(), (1000 + 2000) * 3);
}

#[test]
fn test_duration_overflow() {
    let texture_table = TexturesTable { textures: vec![] };
    // Manual buffer for composed segment that causes overflow
    let mut buffer = vec![0u8; 100];
    buffer[0] = 0x00; // id_len=1
    buffer[1] = 1;    // starting_id = 1
    buffer[2] = 2;    // n=2
    buffer[3] = 1;    // r=1
    
    // Raw section: r=1, offset_size=1, offset=8, payload=[dur=MAX, canvas=[]]
    buffer[4] = 1; // raw_offset_size
    buffer[5] = 10; // offset pointing to end of raw record (8 dur + 2 canvas empty)
    // raw payload
    let max_dur = u64::MAX;
    buffer[6..14].copy_from_slice(&max_dur.to_le_bytes());
    buffer[14] = 0; // canvas elements count low byte
    buffer[15] = 0; // canvas elements count high byte
    
    // Composed section: c=1, offset_size=1, offset=2, payload=[rep=2, id=0]
    buffer[16] = 1; // composed_offset_size
    buffer[17] = 2; // offset
    buffer[18] = 2; // rep=2
    buffer[19] = 0; // id=0 (points to raw segment)
    
    let ts = TimerSegments::new(&buffer[..20], texture_table.textures.len() as u16, 2, 65535).unwrap();
    assert_eq!(ts.get_duration(0).unwrap(), u64::MAX);
    assert_eq!(ts.get_duration(1), Err(TimerSegmentsError::ArithmeticOverflow));
}

#[test]
fn test_timestamp_lookup() {
    let texture_table = TexturesTable { textures: vec![] };
    let mut buffer = vec![0u8; 100];
    buffer[0] = 0x00; // id_len=1, restart=false
    buffer[1] = 2;    // starting_id = 2 (composed)
    buffer[2] = 3;    // n=3
    buffer[3] = 2;    // r=2
    
    // Raw 0: 1000ms
    // Raw 1: 2000ms
    // Composed 2: [Raw 0, Raw 1] x 2 = 6000ms
    
    // Raw section
    buffer[4] = 1; // raw_offset_size
    buffer[5] = 10; // raw 0 end
    buffer[6] = 20; // raw 1 end
    // Raw 0
    buffer[7..15].copy_from_slice(&1000u64.to_le_bytes());
    buffer[15] = 0; buffer[16] = 0;
    // Raw 1
    buffer[17..25].copy_from_slice(&2000u64.to_le_bytes());
    buffer[25] = 0; buffer[26] = 0;
    
    // Composed 2
    buffer[27] = 1; // offset_size
    buffer[28] = 3; // offset
    buffer[29] = 2; // rep=2
    buffer[30] = 0; // id 0
    buffer[31] = 1; // id 1
    
    let ts = TimerSegments::new(&buffer[..32], texture_table.textures.len() as u16, 2, 65535).unwrap();
    
    // [0, 1000) -> 0
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(0).unwrap(), 0);
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(999).unwrap(), 0);
    
    // [1000, 3000) -> 1
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(1000).unwrap(), 1);
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(2999).unwrap(), 1);
    
    // [3000, 4000) -> 0
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(3000).unwrap(), 0);
    
    // [4000, 6000) -> 1
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(5999).unwrap(), 1);
    
    // Playback ended (restart=false) -> return final raw segment ID 1
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(6000).unwrap(), 1);
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(10000).unwrap(), 1);
}

#[test]
fn test_restart_behavior() {
    let texture_table = TexturesTable { textures: vec![] };
    let mut buffer = vec![0u8; 100];
    buffer[0] = 0x04; // id_len=1, restart=true
    buffer[1] = 0;    // starting_id = 0
    buffer[2] = 1;    // n=1
    buffer[3] = 1;    // r=1
    
    // Raw 0: 1000ms
    buffer[4] = 1; // offset_size
    buffer[5] = 10;
    buffer[6..14].copy_from_slice(&1000u64.to_le_bytes());
    buffer[14] = 0; buffer[15] = 0;
    
    let ts = TimerSegments::new(&buffer[..16], texture_table.textures.len() as u16, 2, 65535).unwrap();
    
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(0).unwrap(), 0);
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(999).unwrap(), 0);
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(1000).unwrap(), 0);
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(2500).unwrap(), 0);
}

#[test]
fn test_zero_duration() {
    let texture_table = TexturesTable { textures: vec![] };
    let mut buffer = vec![0u8; 100];
    buffer[0] = 0x00; // id_len=1, restart=false
    buffer[1] = 2;    // starting_id = 2 (composed)
    buffer[2] = 3;    // n=3
    buffer[3] = 2;    // r=2
    
    // Raw 0: 0ms
    // Raw 1: 1000ms
    buffer[4] = 1; // offset_size
    buffer[5] = 10;
    buffer[6] = 20;
    // Raw 0
    buffer[7..15].copy_from_slice(&0u64.to_le_bytes());
    buffer[15] = 0; buffer[16] = 0;
    // Raw 1
    buffer[17..25].copy_from_slice(&1000u64.to_le_bytes());
    buffer[25] = 0; buffer[26] = 0;
    
    // Composed 2: [Raw 0, Raw 1]
    buffer[27] = 1; // offset_size
    buffer[28] = 3; // offset
    buffer[29] = 1; // rep=1
    buffer[30] = 0;
    buffer[31] = 1;

    let ts = TimerSegments::new(&buffer[..32], texture_table.textures.len() as u16, 2, 65535).unwrap();
    
    // Raw 0 is [0, 0), Raw 1 is [0, 1000). At t=0, Raw 1 should be active.
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(0).unwrap(), 1);
}

#[test]
fn test_entirely_zero_duration_sequence() {
    let texture_table = TexturesTable { textures: vec![] };
    let mut buffer = vec![0u8; 100];
    buffer[0] = 0x00; // id_len=1, restart=false
    buffer[1] = 0;    // starting_id = 0
    buffer[2] = 1;    // n=1
    buffer[3] = 1;    // r=1
    
    // Raw 0: 0ms
    buffer[4] = 1; // offset_size
    buffer[5] = 10;
    buffer[6..14].copy_from_slice(&0u64.to_le_bytes());
    buffer[14] = 0; buffer[15] = 0;
    
    let ts = TimerSegments::new(&buffer[..16], texture_table.textures.len() as u16, 2, 65535).unwrap();
    
    // Should return the raw segment even if duration is 0
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(0).unwrap(), 0);
    assert_eq!(ts.get_timer_segment_id_by_time_since_start(100).unwrap(), 0);
}
