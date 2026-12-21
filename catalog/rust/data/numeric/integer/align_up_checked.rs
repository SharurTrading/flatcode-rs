//! Round an offset upward to a multiple of any nonzero alignment.

/// Round an offset upward to a multiple of any nonzero alignment.
///
/// An already aligned offset is unchanged; returns None if rounding would overflow.
// Alignment is nonzero and its remainder is always smaller; final addition is checked.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn align_up_checked(value: u64, alignment: std::num::NonZeroU64) -> Option<u64> {
    let alignment = alignment.get();
    let remainder = value % alignment;
    let padding = if remainder == 0 {
        0
    } else {
        alignment - remainder
    };
    value.checked_add(padding)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_to_non_power_of_two() {
        assert_eq!(
            align_up_checked(14, std::num::NonZeroU64::new(6).expect("positive")),
            Some(18)
        );
    }

    #[test]
    fn rejects_overflow() {
        assert_eq!(
            align_up_checked(u64::MAX, std::num::NonZeroU64::new(2).expect("positive")),
            None
        );
    }

    #[test]
    fn keeps_aligned_offset() {
        assert_eq!(
            align_up_checked(16, std::num::NonZeroU64::new(8).expect("positive")),
            Some(16)
        );
    }

    #[test]
    fn matches_small_alignment_reference() {
        for alignment in 1..=16_u64 {
            let divisor = std::num::NonZeroU64::new(alignment).expect("positive");
            for value in 0..=31 {
                let expected =
                    (value..=value + alignment).find(|position| position % alignment == 0);
                assert_eq!(align_up_checked(value, divisor), expected);
            }
        }
    }
}
