//! Build successive exact finite-difference rows for an ordered integer sequence.

/// Build successive exact finite-difference rows for an ordered integer sequence.
///
/// Adjacent differences are next minus prior, retaining rows until length one; total stored cells
/// are bounded. Returns `None` if the budget is exceeded, allocation cannot be reserved, or a
/// difference cannot fit `i128`.
#[must_use]
pub fn finite_difference_rows(samples: &[i64], max_cells: usize) -> Option<Vec<Vec<i128>>> {
    let size = samples.len() as u128;
    let cells = size.checked_mul(size.checked_add(1)?)?.checked_div(2)?;
    if cells > max_cells as u128 {
        return None;
    }
    let mut rows = Vec::new();
    if samples.is_empty() {
        return Some(rows);
    }
    rows.try_reserve_exact(samples.len()).ok()?;
    let mut initial = Vec::new();
    initial.try_reserve_exact(samples.len()).ok()?;
    initial.extend(samples.iter().map(|&value| i128::from(value)));
    rows.push(initial);
    while let Some(last) = rows.last().filter(|row| row.len() > 1) {
        let mut differences = Vec::new();
        differences
            .try_reserve_exact(last.len().checked_sub(1)?)
            .ok()?;
        for pair in last.windows(2) {
            differences.push(pair[1].checked_sub(pair[0])?);
        }
        rows.push(differences);
    }
    Some(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs_triangular_difference_table() {
        assert_eq!(
            finite_difference_rows(&[1, 4, 9, 16], 10),
            Some(vec![vec![1, 4, 9, 16], vec![3, 5, 7], vec![2, 2], vec![0]])
        );
    }

    #[test]
    fn rejects_table_above_cell_budget() {
        assert_eq!(finite_difference_rows(&[1, 4, 9, 16], 9), None);
    }

    #[test]
    fn rejects_unrepresentable_difference_within_cell_budget() {
        let samples: Vec<_> = [i64::MIN, i64::MAX].into_iter().cycle().take(66).collect();
        assert_eq!(finite_difference_rows(&samples, 2_211), None);
    }
}
