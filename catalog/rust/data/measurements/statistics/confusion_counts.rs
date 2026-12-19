//! Binary classification counts for aligned observations.

/// Four disjoint outcome counts.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ConfusionCounts {
    /// Correct positive predictions.
    pub true_positive: usize,
    /// Incorrect positive predictions.
    pub false_positive: usize,
    /// Correct negative predictions.
    pub true_negative: usize,
    /// Incorrect negative predictions.
    pub false_negative: usize,
}
/// Paired arrays differ in length.
#[derive(Debug, PartialEq, Eq)]
pub struct PairLength;
/// Counts all aligned outcomes.
///
/// # Errors
/// Rejects actual and predicted arrays of differing lengths.
pub fn confusion_counts(
    actual: &[bool],
    predicted: &[bool],
) -> Result<ConfusionCounts, PairLength> {
    if actual.len() != predicted.len() {
        return Err(PairLength);
    }
    let mut counts = ConfusionCounts::default();
    for (&actual, &predicted) in actual.iter().zip(predicted) {
        let counter = match (actual, predicted) {
            (true, true) => &mut counts.true_positive,
            (true, false) => &mut counts.false_negative,
            (false, true) => &mut counts.false_positive,
            (false, false) => &mut counts.true_negative,
        };
        *counter = counter.saturating_add(1);
    }
    Ok(counts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_all_four_outcomes() {
        assert_eq!(
            confusion_counts(
                &[true, true, false, false, false],
                &[true, false, true, false, false]
            ),
            Ok(ConfusionCounts {
                true_positive: 1,
                false_positive: 1,
                true_negative: 2,
                false_negative: 1
            })
        );
    }

    #[test]
    fn empty_pairs_produce_zero_counts() {
        assert_eq!(confusion_counts(&[], &[]), Ok(ConfusionCounts::default()));
    }

    #[test]
    fn rejects_unpaired_observation() {
        assert_eq!(confusion_counts(&[true], &[]), Err(PairLength));
    }
}
