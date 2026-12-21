//! Determine the number of complete interleaved PCM frames encoded by a byte count.

/// Determine the number of complete interleaved PCM frames encoded by a byte count.
///
/// Every sample uses a fixed positive byte width; partial final frames and overflowing frame width are rejected.
#[must_use]
pub fn pcm_frame_count(
    bytes: usize,
    channels: std::num::NonZeroUsize,
    bytes_per_sample: std::num::NonZeroUsize,
) -> Option<usize> {
    let width = channels.get().checked_mul(bytes_per_sample.get())?;
    if !bytes.is_multiple_of(width) {
        return None;
    }
    bytes.checked_div(width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divides_by_complete_interleaved_frame_width() {
        assert_eq!(
            pcm_frame_count(
                24,
                std::num::NonZeroUsize::new(2).expect("positive"),
                std::num::NonZeroUsize::new(3).expect("positive")
            ),
            Some(4)
        );
    }

    #[test]
    fn rejects_partial_frame() {
        assert_eq!(
            pcm_frame_count(
                23,
                std::num::NonZeroUsize::new(2).expect("positive"),
                std::num::NonZeroUsize::new(3).expect("positive")
            ),
            None
        );
    }
}
