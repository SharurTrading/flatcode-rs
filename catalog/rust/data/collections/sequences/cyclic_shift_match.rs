//! Find the smallest left rotation offset transforming one sequence into another.

/// Rotation matching received inputs of different lengths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RotationLengthMismatch;

/// Find the smallest left rotation offset transforming one sequence into another.
///
/// The empty pair matches at offset zero and equal-length nonrotations produce `Ok(None)`.
///
/// # Errors
/// Reports unequal input lengths.
pub fn cyclic_shift_match<T: Eq>(
    source: &[T],
    target: &[T],
) -> Result<Option<usize>, RotationLengthMismatch> {
    if source.len() != target.len() {
        return Err(RotationLengthMismatch);
    }
    if source.is_empty() {
        return Ok(Some(0));
    }
    Ok((0..source.len()).find(|&offset| {
        source
            .iter()
            .cycle()
            .skip(offset)
            .take(source.len())
            .eq(target)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_length_mismatch_from_nonrotation() {
        assert_eq!(
            cyclic_shift_match(&[1], &[1, 2]),
            Err(RotationLengthMismatch)
        );
        assert_eq!(cyclic_shift_match::<u8>(&[], &[]), Ok(Some(0)));
    }

    #[test]
    fn detects_rotation() {
        assert_eq!(cyclic_shift_match(&[1, 2, 3], &[3, 1, 2]), Ok(Some(2)));
    }

    #[test]
    fn chooses_first_matching_rotation() {
        assert_eq!(
            cyclic_shift_match(&[1, 2, 1, 2], &[2, 1, 2, 1]),
            Ok(Some(1))
        );
    }

    #[test]
    fn rejects_nonrotations() {
        assert_eq!(cyclic_shift_match(&[1, 2, 3], &[3, 2, 1]), Ok(None));
    }
}
