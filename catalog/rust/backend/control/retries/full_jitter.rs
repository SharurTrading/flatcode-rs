//! Jittered delay selection from caller-supplied randomness.

/// Returns a delay in `0..=cap_ticks` chosen by `random`.
///
/// The caller supplies a uniform random `u64`; this function only maps it
/// into range and contains no randomness source of its own. Any modulo
/// bias for caps that are not one below a power of two is the caller's
/// to accept or avoid. A cap of zero always returns zero.
#[must_use]
pub fn full_jitter_delay(cap_ticks: u64, random: u64) -> u64 {
    // Widening to u128 keeps cap == u64::MAX from overflowing cap + 1.
    let span = u128::from(cap_ticks).saturating_add(1);
    let reduced = u128::from(random).checked_rem(span).unwrap_or(0);
    match u64::try_from(reduced) {
        Ok(delay) => delay,
        Err(_) => cap_ticks,
    }
}

/// Returns a delay in `cap_ticks / 2..=cap_ticks` chosen by `random`.
///
/// Half the cap is a fixed floor; the rest is chosen like
/// [`full_jitter_delay`] from the caller-supplied uniform random value.
/// A cap of zero always returns zero.
#[must_use]
pub fn equal_jitter_delay(cap_ticks: u64, random: u64) -> u64 {
    let half_ticks = cap_ticks.checked_div(2).unwrap_or(0);
    half_ticks.saturating_add(full_jitter_delay(
        cap_ticks.saturating_sub(half_ticks),
        random,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_cap_always_returns_zero() {
        assert_eq!(full_jitter_delay(0, 0), 0);
        assert_eq!(full_jitter_delay(0, u64::MAX), 0);
        assert_eq!(equal_jitter_delay(0, 123), 0);
    }

    #[test]
    fn full_jitter_stays_within_cap() {
        for random in [0_u64, 1, 9, 10, 11, 999, u64::MAX] {
            assert!(full_jitter_delay(10, random) <= 10);
        }
        assert_eq!(full_jitter_delay(10, 0), 0);
        assert_eq!(full_jitter_delay(10, 10), 10);
        assert_eq!(full_jitter_delay(10, 11), 0);
    }

    #[test]
    fn full_jitter_handles_maximum_cap_without_overflow() {
        assert_eq!(full_jitter_delay(u64::MAX, 42), 42);
        assert_eq!(full_jitter_delay(u64::MAX, u64::MAX), u64::MAX);
    }

    #[test]
    fn equal_jitter_never_drops_below_half_cap() {
        for random in [0_u64, 1, 50, 51, u64::MAX] {
            let delay = equal_jitter_delay(100, random);
            assert!((50..=100).contains(&delay));
        }
        assert_eq!(equal_jitter_delay(100, 0), 50);
        assert_eq!(equal_jitter_delay(100, 50), 100);
    }

    #[test]
    fn equal_jitter_handles_odd_and_maximum_caps() {
        assert_eq!(equal_jitter_delay(7, 0), 3);
        assert_eq!(equal_jitter_delay(7, 4), 7);
        let delay = equal_jitter_delay(u64::MAX, 0);
        assert_eq!(delay, u64::MAX / 2);
        assert!(equal_jitter_delay(u64::MAX, u64::MAX) >= u64::MAX / 2);
    }

    #[test]
    fn same_inputs_give_same_delay() {
        assert_eq!(full_jitter_delay(1_000, 777), full_jitter_delay(1_000, 777));
        assert_eq!(
            equal_jitter_delay(1_000, 777),
            equal_jitter_delay(1_000, 777)
        );
    }
}
