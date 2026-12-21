//! Interleave channels of identical length in frame-major order.

/// Interleave channels of identical length in frame-major order.
///
/// All channels must have matching lengths; no channels produces an empty output.
#[must_use]
pub fn interleave_equal_channels<T: Copy>(channels: &[&[T]]) -> Option<Vec<T>> {
    let frames = channels.first().map_or(0, |channel| channel.len());
    if channels.iter().any(|channel| channel.len() != frames) {
        return None;
    }
    let mut result = Vec::new();
    result
        .try_reserve_exact(frames.checked_mul(channels.len())?)
        .ok()?;
    for frame in 0..frames {
        for channel in channels {
            result.push(*channel.get(frame)?);
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interleaves_complete_frames() {
        assert_eq!(
            interleave_equal_channels(&[&[1, 2], &[3, 4]]),
            Some(vec![1, 3, 2, 4])
        );
    }

    #[test]
    fn rejects_channel_length_mismatch() {
        assert_eq!(interleave_equal_channels(&[&[1, 2], &[3]]), None);
    }
}
