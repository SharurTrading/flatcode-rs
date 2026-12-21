//! Decode packed little-endian signed 24-bit PCM samples with correct sign extension.

/// Decode packed little-endian signed 24-bit PCM samples with correct sign extension.
///
/// Input length must be divisible by three bytes.
#[must_use]
pub fn pcm_decode_i24_le(bytes: &[u8]) -> Option<Vec<i32>> {
    let (samples, tail) = bytes.as_chunks::<3>();
    if !tail.is_empty() {
        return None;
    }
    Some(
        samples
            .iter()
            .map(|&[low, middle, high]| {
                let sign = if high & 0x80 == 0 { 0 } else { 255 };
                i32::from_le_bytes([low, middle, high, sign])
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_positive_negative_and_extreme_samples() {
        assert_eq!(
            pcm_decode_i24_le(&[0, 0, 0, 255, 255, 127, 0, 0, 128, 255, 255, 255]),
            Some(vec![0, 8_388_607, -8_388_608, -1])
        );
    }

    #[test]
    fn rejects_incomplete_pcm_sample() {
        assert_eq!(pcm_decode_i24_le(&[0, 1]), None);
    }
}
