//! Compute a rectangular outer product from two integer vectors.

/// Compute a rectangular outer product from two integer vectors.
///
/// Output uses row-major order and caller-supplied element limit; individual i32 products fit i64.
#[must_use]
pub fn matrix_outer_product(left: &[i32], right: &[i32], limit: usize) -> Option<Vec<i64>> {
    let count = left.len().checked_mul(right.len())?;
    if count > limit {
        return None;
    }
    let mut result = Vec::new();
    if count == 0 {
        return Some(result);
    }
    result.try_reserve_exact(count).ok()?;
    for &a in left {
        for &b in right {
            result.push(i64::from(a).checked_mul(i64::from(b))?);
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_rectangular_outer_product() {
        assert_eq!(
            matrix_outer_product(&[2, -3], &[1, 4, 0], 6),
            Some(vec![2, 8, 0, -3, -12, 0])
        );
    }

    #[test]
    fn enforces_output_cell_limit() {
        assert_eq!(matrix_outer_product(&[1, 2], &[3, 4], 3), None);
    }
}
