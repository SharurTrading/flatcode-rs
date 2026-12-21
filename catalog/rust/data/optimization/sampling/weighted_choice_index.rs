//! Select a weighted category by mapping a caller-supplied exact draw into cumulative weights.

/// Select a weighted category by mapping a caller-supplied exact draw into cumulative weights.
///
/// Draw must be below the total positive weight; zero-weight categories are never selected.
#[must_use]
pub fn weighted_choice_index(weights: &[u64], draw: u128) -> Option<usize> {
    let mut remaining = draw;
    for (index, &weight) in weights.iter().enumerate() {
        let weight = u128::from(weight);
        if remaining < weight {
            return Some(index);
        }
        remaining = remaining.checked_sub(weight)?;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_draw_to_weighted_partition() {
        assert_eq!(
            [
                weighted_choice_index(&[2, 0, 3], 0),
                weighted_choice_index(&[2, 0, 3], 2),
                weighted_choice_index(&[2, 0, 3], 4)
            ],
            [Some(0), Some(2), Some(2)]
        );
    }

    #[test]
    fn rejects_draw_outside_total_weight() {
        assert_eq!(
            [
                weighted_choice_index(&[2, 3], 5),
                weighted_choice_index(&[0, 0], 0)
            ],
            [None, None]
        );
    }
}
