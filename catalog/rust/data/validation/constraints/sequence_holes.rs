//! Missing ranges in a promised numbered sequence.

use std::ops::RangeInclusive;
/// Invalid sequence or span.
#[derive(Debug, PartialEq, Eq)]
pub enum SequenceIssue {
    /// Declared span is inverted.
    Span,
    /// An observation is out of bounds or not strictly increasing.
    Observation(usize),
}
/// Returns inclusive ranges absent from the observed sequence.
///
/// # Errors
/// Reports an inverted span or the first invalid observation.
pub fn sequence_holes(
    first: u64,
    last: u64,
    observed: &[u64],
) -> Result<Vec<RangeInclusive<u64>>, SequenceIssue> {
    if first > last {
        return Err(SequenceIssue::Span);
    }
    let mut cursor = Some(first);
    let mut holes = Vec::new();
    for (position, &value) in observed.iter().enumerate() {
        let next = cursor.ok_or(SequenceIssue::Observation(position))?;
        if value < next || value > last {
            return Err(SequenceIssue::Observation(position));
        }
        if value > next {
            holes.push(next..=value.saturating_sub(1));
        }
        cursor = value.checked_add(1);
    }
    if let Some(next) = cursor.filter(|&next| next <= last) {
        holes.push(next..=last);
    }
    Ok(holes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_leading_internal_and_trailing_holes() {
        assert_eq!(
            sequence_holes(1, 10, &[3, 4, 8]),
            Ok(vec![1..=2, 5..=7, 9..=10])
        );
    }

    #[test]
    fn handles_maximum_sequence_without_wrapping() {
        assert_eq!(sequence_holes(u64::MAX, u64::MAX, &[u64::MAX]), Ok(vec![]));
        assert_eq!(
            sequence_holes(0, u64::MAX, &[]),
            Ok(std::iter::once(0..=u64::MAX).collect())
        );
    }

    #[test]
    fn rejects_out_of_span_and_repeated_values() {
        assert_eq!(sequence_holes(2, 1, &[]), Err(SequenceIssue::Span));
        assert_eq!(
            sequence_holes(1, 4, &[3, 3]),
            Err(SequenceIssue::Observation(1))
        );
        assert_eq!(
            sequence_holes(1, 4, &[5]),
            Err(SequenceIssue::Observation(0))
        );
    }
}
