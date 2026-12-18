//! CRC-32 for detecting accidental corruption of stored records.

/// Computes the IEEE CRC-32 of bytes. This checksum is for accidental corruption.
#[must_use]
pub fn record_checksum(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let polynomial = if crc & 1 == 0 { 0 } else { 0xedb8_8320 };
            crc = (crc >> 1) ^ polynomial;
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_crc_reference_vectors_and_detects_changed_payload() {
        assert_eq!(record_checksum(b""), 0);
        assert_eq!(record_checksum(b"123456789"), 0xcbf4_3926);
        assert_eq!(record_checksum(&[0]), 0xd202_ef8d);
        assert_ne!(record_checksum(b"123456788"), record_checksum(b"123456789"));
    }
}
