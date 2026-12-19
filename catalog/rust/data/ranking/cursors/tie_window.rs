//! Inclusive ranking cutoff.

/// Expand a top count to include every row tied with the last qualifying score.
/// Rows are already sorted by score. Zero selects none. Equal scores must be contiguous.
#[must_use]
pub fn tie_window<T, K: Eq>(rows: &[T], count: usize, score: impl Fn(&T) -> K) -> &[T] {
    let (head, tail) = rows.split_at(count.min(rows.len()));
    let Some(last) = head.last() else {
        return head;
    };
    let cutoff = score(last);
    let extra = tail.partition_point(|row| score(row) == cutoff);
    &rows[..head.len().saturating_add(extra)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_every_winner_at_the_cutoff_only() {
        let rows = [10, 8, 8, 8, 4];
        assert_eq!(tie_window(&rows, 2, |r| *r), [10, 8, 8, 8]);
        assert_eq!(tie_window(&rows, 1, |r| *r), [10]);
    }

    #[test]
    fn handles_zero_and_oversized_counts() {
        assert_eq!(tie_window(&[1], 0, |r| *r), &[] as &[i32]);
        assert_eq!(tie_window(&[1], usize::MAX, |r| *r), [1]);
    }
}
