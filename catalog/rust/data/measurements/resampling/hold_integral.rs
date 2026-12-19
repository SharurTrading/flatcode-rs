//! Integrate held measurements under a bounded validity interval.

/// Aggregate of observed duration and weighted measurements.
#[derive(Debug, PartialEq, Eq)]
pub struct HeldIntegral {
    /// Duration with a valid held sample.
    pub covered: u64,
    /// Sum of value times covered ticks.
    pub weighted: u128,
}
/// Invalid integration input.
#[derive(Debug, PartialEq, Eq)]
pub enum IntegralError {
    /// Span is inverted.
    Span,
    /// Source times fail strict ordering.
    Order,
    /// Arithmetic exceeds supported range.
    Overflow,
}
/// Integrates held values, excluding unobserved gaps.
///
/// # Errors
/// Rejects reversed spans, invalid source time order and overflow.
pub fn hold_integral(
    samples: &[(u64, u64)],
    start: u64,
    end: u64,
    max_hold: u64,
) -> Result<HeldIntegral, IntegralError> {
    if end < start {
        return Err(IntegralError::Span);
    }
    if samples.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
        return Err(IntegralError::Order);
    }
    let mut result = HeldIntegral {
        covered: 0,
        weighted: 0,
    };
    for (position, &(tick, value)) in samples.iter().enumerate() {
        let next = samples
            .get(position.saturating_add(1))
            .map_or(end, |&(next, _)| next);
        let from = start.max(tick);
        let to = end.min(next).min(tick.saturating_add(max_hold));
        let duration = to.saturating_sub(from);
        result.covered = result
            .covered
            .checked_add(duration)
            .ok_or(IntegralError::Overflow)?;
        let weighted = u128::from(duration)
            .checked_mul(u128::from(value))
            .ok_or(IntegralError::Overflow)?;
        result.weighted = result
            .weighted
            .checked_add(weighted)
            .ok_or(IntegralError::Overflow)?;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_hold_intervals_and_excludes_gaps() {
        assert_eq!(
            hold_integral(&[(1, 3), (7, 4)], 2, 10, 3),
            Ok(HeldIntegral {
                covered: 5,
                weighted: 18
            })
        );
    }

    #[test]
    fn maximum_value_and_duration_fit_widened_product() {
        assert_eq!(
            hold_integral(&[(0, u64::MAX)], 0, u64::MAX, u64::MAX).map(|r| r.covered),
            Ok(u64::MAX)
        );
    }

    #[test]
    fn rejects_reversed_span_and_duplicate_observations() {
        assert_eq!(hold_integral(&[], 3, 2, 2), Err(IntegralError::Span));
        assert_eq!(
            hold_integral(&[(1, 2), (1, 3)], 0, 3, 2),
            Err(IntegralError::Order)
        );
    }
}
