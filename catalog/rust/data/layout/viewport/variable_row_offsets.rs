//! Calculate cumulative row boundaries for variable-height content.

/// Calculate cumulative row boundaries for variable-height content.
///
/// Includes a final sentinel; repeated offsets represent zero-height rows.
// Summing usize-sized collections of u32 heights fits u128 on supported hosts.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn variable_row_offsets(heights: &[u32]) -> Vec<u128> {
    let mut offset = 0_u128;
    let mut offsets = vec![offset];
    for &height in heights {
        offset += u128::from(height);
        offsets.push(offset);
    }
    offsets
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_zero_height_rows() {
        assert_eq!(variable_row_offsets(&[4, 0, 7, 1]), vec![0, 4, 4, 11, 12]);
    }

    #[test]
    fn includes_empty_sentinel() {
        assert_eq!(variable_row_offsets(&[]), vec![0]);
    }
}
