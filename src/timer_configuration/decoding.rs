//! Interne Hilfsfunktionen zur Dekodierung von vorzeichenbehafteten Little-Endian Werten.

pub(crate) fn decode_i24_le(bytes: &[u8]) -> i32 {
    let val = (bytes[0] as i32) | ((bytes[1] as i32) << 8) | ((bytes[2] as i32) << 16);
    // Vorzeichenerweiterung von 24 auf 32 Bit
    if (val & 0x80_0000) != 0 {
        val | !0xFF_FFFF
    } else {
        val
    }
}

pub(crate) fn decode_i32_le(bytes: &[u8]) -> i32 {
    i32::from_le_bytes(bytes.try_into().unwrap())
}

pub(crate) fn decode_i40_le(bytes: &[u8]) -> i64 {
    let val = (bytes[0] as i64)
        | ((bytes[1] as i64) << 8)
        | ((bytes[2] as i64) << 16)
        | ((bytes[3] as i64) << 24)
        | ((bytes[4] as i64) << 32);
    // Vorzeichenerweiterung von 40 auf 64 Bit
    if (val & 0x80_0000_0000) != 0 {
        val | !0xFF_FFFF_FFFF
    } else {
        val
    }
}
