//! Mix signed stereo PCM frames into mono using the mean of the two channels.

/// Mix signed stereo PCM frames into mono using the mean of the two channels.
///
/// Channels use identical i16 sample scales; odd sums truncate toward zero.
// The midpoint of two i16 values remains inside the i16 interval.
#[allow(clippy::arithmetic_side_effects, clippy::cast_possible_truncation)]
#[must_use]
pub fn stereo_pcm_to_mono(samples: &[[i16; 2]]) -> Vec<i16> {
    samples
        .iter()
        .map(|&[left, right]| i32::midpoint(i32::from(left), i32::from(right)) as i16)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixes_positive_and_negative_values() {
        assert_eq!(
            stereo_pcm_to_mono(&[[1000, -500], [-3, 0], [3, 0]]),
            vec![250, -1, 1]
        );
    }

    #[test]
    fn handles_full_pcm_range() {
        assert_eq!(
            stereo_pcm_to_mono(&[[i16::MIN, i16::MIN], [i16::MAX, i16::MAX]]),
            vec![i16::MIN, i16::MAX]
        );
    }
}
