//! Create an exact reservation plan across available capacity in caller-specified order.

/// Create an exact reservation plan across available capacity in caller-specified order.
///
/// Each reservation is bounded by corresponding capacity; returns None if total capacity cannot meet the requested amount.
#[must_use]
pub fn ordered_capacity_reservation(capacities: &[u64], requested: u64) -> Option<Vec<u64>> {
    let mut remaining = requested;
    let mut reservations = Vec::with_capacity(capacities.len());
    for &capacity in capacities {
        let amount = remaining.min(capacity);
        reservations.push(amount);
        remaining = remaining.checked_sub(amount)?;
    }
    (remaining == 0).then_some(reservations)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_prioritized_capacity_before_later_entries() {
        assert_eq!(
            ordered_capacity_reservation(&[2, 4, 9], 5),
            Some(vec![2, 3, 0])
        );
    }

    #[test]
    fn rejects_partial_reservation() {
        assert_eq!(ordered_capacity_reservation(&[2, 3], 6), None);
    }
}
