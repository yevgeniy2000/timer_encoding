use super::*;
use crate::timer_configuration::decoding::*;

#[test]
fn test_i24_decoding() {
    assert_eq!(decode_i24_le(&[0x00, 0x00, 0x00]), 0);
    assert_eq!(decode_i24_le(&[0xFF, 0xFF, 0x7F]), 8_388_607);
    assert_eq!(decode_i24_le(&[0x00, 0x00, 0x80]), -8_388_608);
    assert_eq!(decode_i24_le(&[0xFF, 0xFF, 0xFF]), -1);
}

#[test]
fn test_i48_decoding() {
    assert_eq!(decode_i48_le(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x00]), 0);
    assert_eq!(decode_i48_le(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F]), 140_737_488_355_327);
    assert_eq!(decode_i48_le(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x80]), -140_737_488_355_328);
    assert_eq!(decode_i48_le(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]), -1);
}

#[test]
fn test_timer6() {
    let bytes = [0x01, 0x00, 0x00, 0x00, 0x00, 0x00];
    let t6 = Timer6::new(&bytes).unwrap();
    assert_eq!(t6.offset(), 1);
    assert_eq!(t6.duration(), 0);
    assert!(t6.is_clock());
    assert_eq!(t6.size(), 6);
}

#[test]
fn test_timer8() {
    let bytes = [0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00];
    let t8 = Timer8::new(&bytes).unwrap();
    assert_eq!(t8.offset(), 0);
    assert_eq!(t8.duration(), 1);
    assert!(t8.is_countdown());
    assert_eq!(t8.size(), 8);
}

#[test]
fn test_timer12() {
    let bytes = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
    let t12 = Timer12::new(&bytes).unwrap();
    assert_eq!(t12.offset(), 0);
    assert_eq!(t12.duration(), -1);
    assert!(t12.is_countup());
    assert_eq!(t12.size(), 12);
}

#[test]
fn test_timer_ref() {
    let bytes = [0x01, 0x02, 0x03, 0x04, 0x05, 0x06];
    let t6 = Timer6::new(&bytes).unwrap();
    let tr = TimerRef::Timer6(t6);
    assert_eq!(tr.size(), 6);
    assert_eq!(tr.offset(), 0x030201);
    assert_eq!(tr.duration(), 0x060504);
}

#[cfg(feature = "encoder")]
#[test]
fn test_encoding_roundtrip() {
    let mut buf = [0u8; 12];
    
    // Timer6
    encoder::encode_timer6(8_388_607, -8_388_608, &mut buf).unwrap();
    let t6 = Timer6::new(&buf[0..6]).unwrap();
    assert_eq!(t6.offset(), 8_388_607);
    assert_eq!(t6.duration(), -8_388_608);

    // Timer8
    encoder::encode_timer8(2_147_483_647, -2_147_483_648, &mut buf).unwrap();
    let t8 = Timer8::new(&buf[0..8]).unwrap();
    assert_eq!(t8.offset(), 2_147_483_647);
    assert_eq!(t8.duration(), -2_147_483_648);

    // Timer10
    encoder::encode_timer12(549_755_813_887, -549_755_813_888, &mut buf).unwrap();
    let t12 = Timer12::new(&buf[0..12]).unwrap();
    assert_eq!(t12.offset(), 549_755_813_887);
    assert_eq!(t12.duration(), -549_755_813_888);
}

#[cfg(feature = "encoder")]
#[test]
fn test_out_of_range() {
    let mut buf = [0u8; 10];
    assert!(encoder::encode_timer6(8_388_608, 0, &mut buf).is_err());
    assert!(encoder::encode_timer8(2_147_483_648, 0, &mut buf).is_err());
    assert!(encoder::encode_timer12(549_755_813_888, 0, &mut buf).is_err());
}

#[test]
fn test_invalid_length() {
    let bytes = [0u8; 5];
    assert!(Timer6::new(&bytes).is_err());
    let bytes = [0u8; 7];
    assert!(Timer8::new(&bytes).is_err());
    let bytes = [0u8; 9];
    assert!(Timer12::new(&bytes).is_err());
}
