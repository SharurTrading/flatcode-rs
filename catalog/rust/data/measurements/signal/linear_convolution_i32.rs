//! Compute a full discrete linear convolution of integer signal and kernel.

/// Compute a full discrete linear convolution of integer signal and kernel.
///
/// Returns an empty result if either input is empty; output element count is bounded by the caller.
// Individual products fit i128, and output accumulations and indices use checked arithmetic.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn linear_convolution_i32(
    signal: &[i32],
    kernel: &[i32],
    max_output: usize,
) -> Option<Vec<i128>> {
    if signal.is_empty() || kernel.is_empty() {
        return Some(Vec::new());
    }
    let length = signal.len().checked_add(kernel.len())?.checked_sub(1)?;
    if length > max_output {
        return None;
    }
    let mut output = Vec::new();
    output.try_reserve_exact(length).ok()?;
    output.resize(length, 0_i128);
    for (i, &sample) in signal.iter().enumerate() {
        for (j, &coefficient) in kernel.iter().enumerate() {
            let index = i.checked_add(j)?;
            let value = output.get_mut(index)?;
            *value = value.checked_add(i128::from(sample) * i128::from(coefficient))?;
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_partial_overlap_at_both_ends() {
        assert_eq!(
            linear_convolution_i32(&[1, 2, 3], &[2, -1], 4),
            Some(vec![2, 3, 4, -3])
        );
    }

    #[test]
    fn rejects_excessive_output_length() {
        assert_eq!(linear_convolution_i32(&[1, 2], &[1, 2], 2), None);
    }
}
