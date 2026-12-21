//! Encode signed 32-bit values into range-checked packed little-endian 24-bit PCM.

/// Encode signed 32-bit values into range-checked packed little-endian 24-bit PCM.
///
/// Every sample must lie in -8388608..=8388607, otherwise the buffer is rejected.
#[must_use]
pub fn pcm_encode_i24_le(samples: &[i32]) -> Option<Vec<u8>> {
    let length = samples.len().checked_mul(3)?;
    let mut result = Vec::new();
    result.try_reserve_exact(length).ok()?;
    for &sample in samples {
        if !(-8_388_608..=8_388_607).contains(&sample) {
            return None;
        }
        result.extend_from_slice(&sample.to_le_bytes()[..3]);
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_signed_extreme_pcm_samples() {
        assert_eq!(
            pcm_encode_i24_le(&[0, 8_388_607, -8_388_608, -1]),
            Some(vec![0, 0, 0, 255, 255, 127, 0, 0, 128, 255, 255, 255])
        );
    }

    #[test]
    fn rejects_out_of_range_pcm_values() {
        assert_eq!(
            [
                pcm_encode_i24_le(&[8_388_608]),
                pcm_encode_i24_le(&[-8_388_609])
            ],
            [None, None]
        );
    }
}
