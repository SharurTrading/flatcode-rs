//! Precision and recall with explicit absence.

use crate::confusion_counts::ConfusionCounts;
/// Floor basis-point classification rates.
#[derive(Debug, PartialEq, Eq)]
pub struct ClassificationRates {
    /// Positive precision, absent when no positives were predicted.
    pub precision: Option<u16>,
    /// Positive recall, absent when no positive outcomes occurred.
    pub recall: Option<u16>,
}

fn share(positive: usize, other: usize) -> Option<u16> {
    let numerator = (positive as u128).checked_mul(10_000)?;
    let denominator = (positive as u128).checked_add(other as u128)?;
    u16::try_from(numerator.checked_div(denominator)?).ok()
}
/// Computes precision and recall without fabricating zero-denominator rates.
#[must_use]
pub fn classification_rates(counts: &ConfusionCounts) -> ClassificationRates {
    ClassificationRates {
        precision: share(counts.true_positive, counts.false_positive),
        recall: share(counts.true_positive, counts.false_negative),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::confusion_counts::confusion_counts;

    #[test]
    fn computes_rates_from_distinct_denominators() {
        let counts = confusion_counts(&[true, true, false, false], &[true, false, false, false])
            .expect("aligned outcomes");
        assert_eq!(
            classification_rates(&counts),
            ClassificationRates {
                precision: Some(10_000),
                recall: Some(5000)
            }
        );
    }

    #[test]
    fn undefined_denominators_remain_absent() {
        assert_eq!(
            classification_rates(&ConfusionCounts::default()),
            ClassificationRates {
                precision: None,
                recall: None
            }
        );
    }

    #[test]
    fn zero_precision_has_defined_denominator() {
        let counts = ConfusionCounts {
            false_positive: 1,
            ..ConfusionCounts::default()
        };
        assert_eq!(
            classification_rates(&counts),
            ClassificationRates {
                precision: Some(0),
                recall: None
            }
        );
    }
}
