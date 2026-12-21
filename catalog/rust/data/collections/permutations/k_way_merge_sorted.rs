//! Merge multiple ascending slices using a heap of current heads.

/// Merge multiple ascending slices using a heap of current heads.
///
/// All slices must be sorted; equal values retain slice order then within-slice order.
#[must_use]
pub fn k_way_merge_sorted<'a, T: Ord>(inputs: &[&'a [T]]) -> Option<Vec<&'a T>> {
    use std::{cmp::Reverse, collections::BinaryHeap};
    if inputs.iter().any(|input| !input.is_sorted()) {
        return None;
    }
    let mut heap = BinaryHeap::new();
    for (source, input) in inputs.iter().enumerate() {
        if let Some(value) = input.first() {
            heap.push(Reverse((value, source, 0_usize)));
        }
    }
    let mut output = Vec::new();
    while let Some(Reverse((value, source, index))) = heap.pop() {
        output.push(value);
        let next = index.checked_add(1)?;
        if let Some(value) = inputs[source].get(next) {
            heap.push(Reverse((value, source, next)));
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_multiple_inputs_and_duplicates() {
        assert_eq!(
            k_way_merge_sorted(&[&[1, 4], &[2, 4], &[], &[0, 9]]),
            Some(vec![&0, &1, &2, &4, &4, &9])
        );
    }

    #[test]
    fn rejects_unsorted_source() {
        assert_eq!(k_way_merge_sorted(&[&[1, 2], &[3, 1]]), None);
    }
}
