//! Choose a maximum total weight subset of nonoverlapping intervals.

/// Choose a maximum total weight subset of nonoverlapping intervals.
///
/// Jobs are (start, end, weight), half-open and nonempty; ties retain the previous best selection.
// Each position plus one is inside the checked extra DP cell.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn weighted_interval_selection(jobs: &[(u64, u64, u64)]) -> Option<Vec<usize>> {
    if jobs.iter().any(|&(start, end, _)| start >= end) {
        return None;
    }
    let mut order: Vec<_> = (0..jobs.len()).collect();
    order.sort_unstable_by_key(|&index| (jobs[index].1, jobs[index].0, index));
    let mut best = vec![0_u128; jobs.len().checked_add(1)?];
    let mut decision = vec![None; jobs.len()];
    for (position, &index) in order.iter().enumerate() {
        let (start, _, weight) = jobs[index];
        let predecessor = order[..position].partition_point(|&index| jobs[index].1 <= start);
        let taking = best[predecessor].checked_add(u128::from(weight))?;
        if taking > best[position] {
            best[position + 1] = taking;
            decision[position] = Some(predecessor);
        } else {
            best[position + 1] = best[position];
        }
    }
    let mut chosen = Vec::new();
    let mut position = jobs.len();
    while let Some(current) = position.checked_sub(1) {
        if let Some(predecessor) = decision[current] {
            chosen.push(order[current]);
            position = predecessor;
        } else {
            position = current;
        }
    }
    chosen.reverse();
    Some(chosen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_highest_combined_weight() {
        assert_eq!(
            weighted_interval_selection(&[(0, 5, 7), (0, 2, 5), (2, 5, 5)]),
            Some(vec![1, 2])
        );
    }

    #[test]
    fn rejects_invalid_interval() {
        assert_eq!(weighted_interval_selection(&[(2, 2, 10)]), None);
    }

    #[test]
    fn matches_small_subset_search() {
        let jobs = [(0, 2, 2), (1, 4, 7), (2, 4, 4), (4, 6, 3), (3, 6, 10)];
        for enabled in 0..32_u8 {
            let sample: Vec<_> = jobs
                .iter()
                .enumerate()
                .filter(|(index, _)| enabled & (1 << index) != 0)
                .map(|(_, job)| *job)
                .collect();
            let selected = weighted_interval_selection(&sample).expect("valid intervals");
            let weight: u64 = selected.iter().map(|&index| sample[index].2).sum();
            let mut best = 0;
            for mask in 0..(1 << sample.len()) {
                let chosen: Vec<_> = sample
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1 << index) != 0)
                    .map(|(_, job)| job)
                    .collect();
                if chosen
                    .iter()
                    .enumerate()
                    .all(|(i, a)| chosen.iter().skip(i + 1).all(|b| a.1 <= b.0 || b.1 <= a.0))
                {
                    best = best.max(chosen.iter().map(|job| job.2).sum::<u64>());
                }
            }
            assert_eq!(weight, best);
            assert!(
                selected
                    .windows(2)
                    .all(|pair| sample[pair[0]].1 <= sample[pair[1]].0)
            );
        }
    }
}
