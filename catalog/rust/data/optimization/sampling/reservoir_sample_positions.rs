//! Select a fixed-size reservoir of positions using caller-provided bounded draws.

/// Select a fixed-size reservoir of positions using caller-provided bounded draws.
///
/// Count must not exceed length; each draw is from `0..current_seen_count`; uniform independent draws yield uniform sampling without replacement.
#[must_use]
pub fn reservoir_sample_positions(
    length: usize,
    count: usize,
    mut draw: impl FnMut(std::num::NonZeroUsize) -> Option<usize>,
) -> Option<Vec<usize>> {
    if count > length {
        return None;
    }
    let mut sample = Vec::new();
    sample.try_reserve_exact(count).ok()?;
    sample.extend(0..count);
    if count == 0 {
        return Some(sample);
    }
    for index in count..length {
        let bound = std::num::NonZeroUsize::new(index.checked_add(1)?)?;
        let slot = draw(bound)?;
        if slot >= bound.get() {
            return None;
        }
        if let Some(position) = sample.get_mut(slot) {
            *position = index;
        }
    }
    sample.sort_unstable();
    Some(sample)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unrepresentable_sample_before_drawing() {
        let mut called = false;
        assert_eq!(
            reservoir_sample_positions(usize::MAX, usize::MAX, |_| {
                called = true;
                None
            }),
            None
        );
        assert!(!called);
    }

    #[test]
    fn replaces_reservoir_positions_from_injected_draws() {
        assert_eq!(
            reservoir_sample_positions(5, 2, |_| Some(0)),
            Some(vec![1, 4])
        );
    }

    #[test]
    fn rejects_invalid_sample_size_or_draw() {
        assert_eq!(
            [
                reservoir_sample_positions(2, 3, |_| Some(0)),
                reservoir_sample_positions(3, 1, |bound| Some(bound.get()))
            ],
            [None, None]
        );
    }

    #[test]
    fn does_not_request_draws_for_empty_or_full_sample() {
        assert_eq!(
            [
                reservoir_sample_positions(3, 0, |_| None),
                reservoir_sample_positions(3, 3, |_| None)
            ],
            [Some(vec![]), Some(vec![0, 1, 2])]
        );
    }
}
