//! Probabilistic load shedding that ramps linearly above a load threshold.

/// Basis points in a whole: `10_000` means 100 percent.
const FULL_BP: u32 = 10_000;

/// Returns what fraction of work to shed at `load_bp`, in basis points.
///
/// The curve is zero at or below `start_shedding_bp`, rises linearly, and
/// reaches `10_000` (shed everything) when `load_bp` reaches `10_000`.
/// Load above `10_000` clamps to full shedding. A start at or above
/// `10_000` disables shedding entirely.
///
/// ```
/// use app_components::load_shedder::shed_threshold_bp;
/// assert_eq!(shed_threshold_bp(8_000, 8_000), 0);
/// assert_eq!(shed_threshold_bp(9_000, 8_000), 5_000);
/// assert_eq!(shed_threshold_bp(10_000, 8_000), 10_000);
/// ```
#[must_use]
pub fn shed_threshold_bp(load_bp: u32, start_shedding_bp: u32) -> u32 {
    let start_bp = start_shedding_bp.min(FULL_BP);
    if start_bp == FULL_BP {
        return 0;
    }
    let clamped_load_bp = load_bp.min(FULL_BP);
    if clamped_load_bp <= start_bp {
        return 0;
    }
    let above_start = clamped_load_bp.saturating_sub(start_bp);
    let span = FULL_BP.saturating_sub(start_bp);
    above_start
        .saturating_mul(FULL_BP)
        .checked_div(span)
        .unwrap_or(FULL_BP)
}

/// Decides whether one unit of work is shed at `load_bp`.
///
/// `random` is caller-supplied and folded into basis points, so the caller
/// owns the randomness source and its quality. The same inputs always give
/// the same decision.
#[must_use]
pub fn should_shed(load_bp: u32, start_shedding_bp: u32, random: u64) -> bool {
    let threshold_bp = shed_threshold_bp(load_bp, start_shedding_bp);
    if threshold_bp == 0 {
        return false;
    }
    let draw = random.checked_rem(u64::from(FULL_BP)).unwrap_or(0);
    u32::try_from(draw).unwrap_or(FULL_BP) < threshold_bp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_shedding_at_or_below_start() {
        assert_eq!(shed_threshold_bp(0, 8_000), 0);
        assert_eq!(shed_threshold_bp(7_999, 8_000), 0);
        assert_eq!(shed_threshold_bp(8_000, 8_000), 0);
        assert!(!should_shed(8_000, 8_000, 0));
    }

    #[test]
    fn threshold_rises_linearly_to_full_at_max_load() {
        assert_eq!(shed_threshold_bp(8_500, 8_000), 2_500);
        assert_eq!(shed_threshold_bp(9_000, 8_000), 5_000);
        assert_eq!(shed_threshold_bp(9_500, 8_000), 7_500);
        assert_eq!(shed_threshold_bp(10_000, 8_000), 10_000);
    }

    #[test]
    fn load_above_maximum_clamps_to_full_shedding() {
        assert_eq!(shed_threshold_bp(10_001, 8_000), 10_000);
        assert_eq!(shed_threshold_bp(u32::MAX, 8_000), 10_000);
        assert!(should_shed(u32::MAX, 8_000, 9_999));
    }

    #[test]
    fn start_at_or_above_maximum_disables_shedding() {
        assert_eq!(shed_threshold_bp(10_000, 10_000), 0);
        assert_eq!(shed_threshold_bp(u32::MAX, 20_000), 0);
        assert!(!should_shed(10_000, 10_000, 0));
    }

    #[test]
    fn zero_start_sheds_in_direct_proportion_to_load() {
        assert_eq!(shed_threshold_bp(0, 0), 0);
        assert_eq!(shed_threshold_bp(2_500, 0), 2_500);
        assert_eq!(shed_threshold_bp(10_000, 0), 10_000);
    }

    #[test]
    fn draw_below_threshold_sheds_and_at_it_does_not() {
        // Halfway load sheds draws 0..5_000 out of every 10_000.
        assert!(should_shed(9_000, 8_000, 0));
        assert!(should_shed(9_000, 8_000, 4_999));
        assert!(!should_shed(9_000, 8_000, 5_000));
        assert!(!should_shed(9_000, 8_000, 9_999));
        // Draws fold modulo 10_000, so 10_000 behaves like 0.
        assert!(should_shed(9_000, 8_000, 10_000));
        assert!(should_shed(9_000, 8_000, 14_999));
        assert!(!should_shed(9_000, 8_000, 15_000));
    }
}
