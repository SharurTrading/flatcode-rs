//! Determine the common broadcast shape for two trailing-aligned multidimensional arrays.

/// Determine the common broadcast shape for two trailing-aligned multidimensional arrays.
///
/// Aligned dimensions must be equal or one must be one; zero with one broadcasts to zero.
#[must_use]
pub fn broadcast_shape(left: &[usize], right: &[usize]) -> Option<Vec<usize>> {
    let count = left.len().max(right.len());
    let mut output = Vec::with_capacity(count);
    let mut left = left.iter().rev();
    let mut right = right.iter().rev();
    for _ in 0..count {
        let a = left.next().copied().unwrap_or(1);
        let b = right.next().copied().unwrap_or(1);
        let dimension = if a == b || b == 1 {
            a
        } else if a == 1 {
            b
        } else {
            return None;
        };
        output.push(dimension);
    }
    output.reverse();
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligns_trailing_dimensions_and_expands_unit_axes() {
        assert_eq!(broadcast_shape(&[2, 1, 4], &[3, 4]), Some(vec![2, 3, 4]));
    }

    #[test]
    fn preserves_empty_axis_and_rejects_conflicting_dimensions() {
        assert_eq!(
            [
                broadcast_shape(&[0, 3], &[1, 3]),
                broadcast_shape(&[2, 3], &[4, 3])
            ],
            [Some(vec![0, 3]), None]
        );
    }
}
