//! Distribute a viewport's remaining width among a fixed number of columns.

/// Distribute a viewport's remaining width among a fixed number of columns.
///
/// Internal gaps are removed before distribution; earlier columns receive one extra unit on a remainder.
// The column count is nonzero, and gap and column width totals use checked arithmetic.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn fit_grid_cell_widths(
    width: u64,
    columns: std::num::NonZeroUsize,
    gap: u64,
) -> Option<Vec<u64>> {
    let count = u64::try_from(columns.get()).ok()?;
    let gaps = count.checked_sub(1)?.checked_mul(gap)?;
    let usable = width.checked_sub(gaps)?;
    let mut output = Vec::new();
    output.try_reserve_exact(columns.get()).ok()?;
    for position in 0..count {
        output.push((usable / count).checked_add(u64::from(position < usable % count))?);
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_container_including_internal_gaps() {
        assert_eq!(
            fit_grid_cell_widths(12, std::num::NonZeroUsize::new(3).expect("positive"), 1),
            Some(vec![4, 3, 3])
        );
    }

    #[test]
    fn rejects_gap_width_exceeding_viewport() {
        assert_eq!(
            fit_grid_cell_widths(1, std::num::NonZeroUsize::new(3).expect("positive"), 1),
            None
        );
    }
}
