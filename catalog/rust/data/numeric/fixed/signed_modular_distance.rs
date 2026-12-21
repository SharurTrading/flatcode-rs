//! Find the shortest signed displacement between two positions on a modular axis.

/// Find the shortest signed displacement between two positions on a modular axis.
///
/// Positions must be below modulus; ties at half a turn choose the positive direction.
#[must_use]
pub fn signed_modular_distance(from: u32, to: u32, modulus: std::num::NonZeroU32) -> Option<i64> {
    let modulus = i64::from(modulus.get());
    let (from, to) = (i64::from(from), i64::from(to));
    if from >= modulus || to >= modulus {
        return None;
    }
    let forward = to.checked_sub(from)?.rem_euclid(modulus);
    let backward = forward.checked_sub(modulus)?;
    Some(if forward <= backward.checked_neg()? {
        forward
    } else {
        backward
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_shortest_wraparound_distance() {
        assert_eq!(
            [
                signed_modular_distance(9, 1, std::num::NonZeroU32::new(10).expect("positive")),
                signed_modular_distance(1, 9, std::num::NonZeroU32::new(10).expect("positive"))
            ],
            [Some(2), Some(-2)]
        );
    }

    #[test]
    fn uses_positive_half_turn_tie() {
        assert_eq!(
            signed_modular_distance(7, 2, std::num::NonZeroU32::new(10).expect("positive")),
            Some(5)
        );
    }
}
