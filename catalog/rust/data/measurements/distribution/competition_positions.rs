//! Competition ranking with ties.

/// Returns ordered row references paired with their one-based competition rank.
#[must_use]
pub fn competition_positions<T, K: Ord>(rows: &[T], score: impl Fn(&T) -> K) -> Vec<(usize, &T)> {
    let mut ordered: Vec<_> = rows.iter().map(|row| (score(row), row)).collect();
    ordered.sort_by(|a, b| b.0.cmp(&a.0));
    let mut rank = 0;
    let mut previous = None;
    ordered
        .into_iter()
        .enumerate()
        .map(|(i, (key, row))| {
            if previous.as_ref() != Some(&key) {
                rank = i.saturating_add(1);
            }
            previous = Some(key);
            (rank, row)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn assigns_equal_rank_to_ties_and_skips_next_position() {
        let rows = [("a", 9), ("b", 10), ("c", 9), ("d", 8)];
        assert_eq!(
            competition_positions(&rows, |r| r.1),
            vec![(1, &rows[1]), (2, &rows[0]), (2, &rows[2]), (4, &rows[3])]
        );
    }

    #[test]
    fn empty_input_has_no_ranked_rows() {
        assert_eq!(competition_positions::<i32, _>(&[], |v| *v), Vec::new());
    }
}
