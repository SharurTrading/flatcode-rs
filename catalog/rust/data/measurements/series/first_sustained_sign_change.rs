//! Locate the first opposite-sign run sustained for a configured number of consecutive observations.

/// Locate the first opposite-sign run sustained for a configured number of consecutive observations.
///
/// The initial nonzero sample determines baseline sign; zero breaks candidate runs; returns the start of the first qualifying opposite run.
#[must_use]
pub fn first_sustained_sign_change(
    samples: &[i64],
    minimum: std::num::NonZeroUsize,
) -> Option<usize> {
    let baseline = samples
        .iter()
        .copied()
        .find(|&sample| sample != 0)?
        .signum();
    let mut start = None;
    for (index, &sample) in samples.iter().enumerate() {
        if sample.signum() == baseline.checked_neg()? {
            let first = *start.get_or_insert(index);
            if index.checked_sub(first)?.checked_add(1)? == minimum.get() {
                return Some(first);
            }
        } else {
            start = None;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_isolated_reversals_and_reports_sustained_start() {
        assert_eq!(
            first_sustained_sign_change(
                &[2, -1, 2, -1, -2, -3],
                std::num::NonZeroUsize::new(2).expect("positive")
            ),
            Some(3)
        );
    }

    #[test]
    fn zeros_break_candidate_run() {
        assert_eq!(
            first_sustained_sign_change(
                &[-1, 2, 0, 3],
                std::num::NonZeroUsize::new(2).expect("positive")
            ),
            None
        );
    }
}
