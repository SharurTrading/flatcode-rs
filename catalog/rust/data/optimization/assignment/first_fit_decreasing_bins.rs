//! Pack items into bins by largest-first first-fit decreasing order.

/// Pack items into bins by largest-first first-fit decreasing order.
///
/// Items cannot exceed capacity; zero sizes are allowed; output identifies original item indexes; heuristic does not guarantee optimal bin count.
#[must_use]
pub fn first_fit_decreasing_bins(
    items: &[u64],
    capacity: std::num::NonZeroU64,
) -> Option<Vec<Vec<usize>>> {
    let cap = capacity.get();
    if items.iter().any(|&size| size > cap) {
        return None;
    }
    let mut ordered: Vec<_> = (0..items.len()).collect();
    ordered.sort_unstable_by(|&left, &right| items[right].cmp(&items[left]).then(left.cmp(&right)));
    let mut bins: Vec<(u64, Vec<usize>)> = Vec::new();
    for index in ordered {
        let size = items[index];
        if let Some((remaining, contents)) =
            bins.iter_mut().find(|(remaining, _)| *remaining >= size)
        {
            *remaining = remaining.checked_sub(size)?;
            contents.push(index);
        } else {
            bins.push((cap.checked_sub(size)?, vec![index]));
        }
    }
    Some(bins.into_iter().map(|(_, items)| items).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_largest_items_before_smaller_ones() {
        assert_eq!(
            first_fit_decreasing_bins(
                &[2, 5, 4, 3],
                std::num::NonZeroU64::new(7).expect("positive")
            ),
            Some(vec![vec![1, 0], vec![2, 3]])
        );
    }

    #[test]
    fn rejects_item_exceeding_capacity() {
        assert_eq!(
            first_fit_decreasing_bins(&[8], std::num::NonZeroU64::new(7).expect("positive")),
            None
        );
    }

    #[test]
    fn covers_each_item_once_without_exceeding_capacity() {
        for encoded in 0..256_u64 {
            let values = std::array::from_fn::<_, 4, _>(|index| {
                encoded / 4_u64.pow(u32::try_from(index).expect("small index")) % 4
            });
            let cap = std::num::NonZeroU64::new(4).expect("positive");
            let bins = first_fit_decreasing_bins(&values, cap).expect("all items fit");
            assert!(
                bins.iter()
                    .all(|bin| bin.iter().map(|&index| values[index]).sum::<u64>() <= 4)
            );
            let mut indexes: Vec<_> = bins.into_iter().flatten().collect();
            indexes.sort_unstable();
            assert_eq!(indexes, [0, 1, 2, 3]);
        }
    }
}
