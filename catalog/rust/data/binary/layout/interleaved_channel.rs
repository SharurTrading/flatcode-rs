//! Read one channel from a frame-interleaved sequence without copying samples.

/// Read one channel from a frame-interleaved sequence without copying samples.
///
/// Every frame must be complete and channel must be in range.
#[must_use]
pub fn interleaved_channel<T>(
    samples: &[T],
    channels: std::num::NonZeroUsize,
    channel: usize,
) -> Option<impl Iterator<Item = &T>> {
    let channels = channels.get();
    if channel >= channels || !samples.len().is_multiple_of(channels) {
        return None;
    }
    Some(samples.iter().skip(channel).step_by(channels))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_one_channel_across_frames() {
        assert_eq!(
            interleaved_channel(
                &[1, 8, 2, 9, 3, 10],
                std::num::NonZeroUsize::new(2).expect("positive"),
                1
            )
            .map(|iter| iter.copied().collect::<Vec<_>>()),
            Some(vec![8, 9, 10])
        );
    }

    #[test]
    fn rejects_partial_frame() {
        assert!(
            interleaved_channel(
                &[1, 2, 3],
                std::num::NonZeroUsize::new(2).expect("positive"),
                0
            )
            .is_none()
        );
    }
}
