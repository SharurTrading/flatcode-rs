//! Find a minimum-count multiset of unlimited integer denominations summing exactly to an amount.

/// Why the denomination search could not be evaluated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DenominationError {
    /// Required cells exceed the provided budget or the representable size.
    Budget,
    /// Working or result storage cannot be reserved.
    Capacity,
    /// Checked table arithmetic or reconstruction failed.
    InvalidTable,
}

/// Find a minimum-count multiset of unlimited integer denominations summing exactly to an amount.
///
/// Ties favor earlier denominations; an unreachable amount produces `Ok(None)`.
///
/// # Errors
/// Reports an exceeded cell budget, unavailable storage or inconsistent table arithmetic.
pub fn minimum_denominations(
    amount: usize,
    denominations: &[std::num::NonZeroUsize],
    max_cells: usize,
) -> Result<Option<Vec<usize>>, DenominationError> {
    let cells = amount.checked_add(1).ok_or(DenominationError::Budget)?;
    if cells > max_cells {
        return Err(DenominationError::Budget);
    }
    let mut table = Vec::new();
    table
        .try_reserve_exact(cells)
        .map_err(|_| DenominationError::Capacity)?;
    table.resize(cells, None::<(usize, usize)>);
    table[0] = Some((0, 0));
    for subtotal in 1..=amount {
        for denomination in denominations {
            let size = denomination.get();
            let Some(prior) = subtotal.checked_sub(size).and_then(|index| table[index]) else {
                continue;
            };
            let count = prior
                .0
                .checked_add(1)
                .ok_or(DenominationError::InvalidTable)?;
            if table[subtotal].is_none_or(|(best, _)| count < best) {
                table[subtotal] = Some((count, size));
            }
        }
    }
    let Some((count, _)) = table[amount] else {
        return Ok(None);
    };
    let mut chosen = Vec::new();
    chosen
        .try_reserve_exact(count)
        .map_err(|_| DenominationError::Capacity)?;
    let mut remaining = amount;
    while remaining != 0 {
        let (_, size) = table[remaining].ok_or(DenominationError::InvalidTable)?;
        chosen.push(size);
        remaining = remaining
            .checked_sub(size)
            .ok_or(DenominationError::InvalidTable)?;
    }
    Ok(Some(chosen))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_zero_amount_and_unrepresentable_table() {
        assert_eq!(minimum_denominations(0, &[], 1), Ok(Some(vec![])));
        assert_eq!(
            minimum_denominations(usize::MAX, &[], usize::MAX),
            Err(DenominationError::Budget)
        );
        assert_eq!(
            minimum_denominations(usize::MAX.saturating_sub(1), &[], usize::MAX),
            Err(DenominationError::Capacity)
        );
    }

    #[test]
    fn finds_solution_better_than_largest_first() {
        assert_eq!(
            minimum_denominations(
                6,
                &[
                    std::num::NonZeroUsize::new(4).expect("positive"),
                    std::num::NonZeroUsize::new(3).expect("positive"),
                    std::num::NonZeroUsize::MIN
                ],
                7
            ),
            Ok(Some(vec![3, 3]))
        );
    }

    #[test]
    fn rejects_impossible_and_excessive_tables() {
        assert_eq!(
            [
                minimum_denominations(3, &[std::num::NonZeroUsize::new(2).expect("positive")], 4),
                minimum_denominations(3, &[std::num::NonZeroUsize::MIN], 3)
            ],
            [Ok(None), Err(DenominationError::Budget)]
        );
    }
}
