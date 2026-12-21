//! Generate a Fisher-Yates reorder plan using caller-provided bounded draws.

/// Generate a Fisher-Yates reorder plan using caller-provided bounded draws.
///
/// Each draw must fall in the supplied exclusive bound; a uniform independent source gives each permutation equal probability.
#[must_use]
pub fn shuffle_permutation(
    length: usize,
    mut draw: impl FnMut(std::num::NonZeroUsize) -> Option<usize>,
) -> Option<Vec<usize>> {
    let mut order = Vec::new();
    order.try_reserve_exact(length).ok()?;
    order.extend(0..length);
    for index in (1..length).rev() {
        let bound = std::num::NonZeroUsize::new(index.checked_add(1)?)?;
        let choice = draw(bound)?;
        if choice >= bound.get() {
            return None;
        }
        order.swap(index, choice);
    }
    Some(order)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unrepresentable_sample_before_drawing() {
        let mut called = false;
        assert_eq!(
            shuffle_permutation(usize::MAX, |_| {
                called = true;
                None
            }),
            None
        );
        assert!(!called);
    }

    #[test]
    fn uses_bounded_draws_in_decreasing_order() {
        assert_eq!(
            {
                let mut bounds = Vec::new();
                let order = shuffle_permutation(4, |bound| {
                    bounds.push(bound.get());
                    Some(0)
                });
                (bounds, order)
            },
            (vec![4, 3, 2], Some(vec![1, 2, 3, 0]))
        );
    }

    #[test]
    fn rejects_invalid_draw() {
        assert_eq!(shuffle_permutation(3, |bound| Some(bound.get())), None);
    }
}
