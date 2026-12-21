//! Determine every node's depth in a parent-index forest.

/// Determine every node's depth in a parent-index forest.
///
/// Parent indexes must be valid and acyclic; roots have depth zero; node numbering need not follow depth.
#[must_use]
pub fn forest_depths(parents: &[Option<usize>]) -> Option<Vec<usize>> {
    let mut depths = vec![None; parents.len()];
    let mut active = vec![false; parents.len()];
    for root in 0..parents.len() {
        let mut chain = Vec::new();
        let mut cursor = Some(root);
        let mut inherited = None::<usize>;
        while let Some(index) = cursor {
            if let Some(depth) = *depths.get(index)? {
                inherited = Some(depth);
                break;
            }
            let visiting = active.get_mut(index)?;
            if *visiting {
                return None;
            }
            *visiting = true;
            chain.push(index);
            cursor = *parents.get(index)?;
        }
        for index in chain.into_iter().rev() {
            let depth = match inherited {
                None => 0,
                Some(previous) => previous.checked_add(1)?,
            };
            depths[index] = Some(depth);
            active[index] = false;
            inherited = Some(depth);
        }
    }
    depths.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_depths_independent_of_input_order() {
        assert_eq!(
            forest_depths(&[Some(2), None, Some(1), Some(2)]),
            Some(vec![2, 0, 1, 2])
        );
    }

    #[test]
    fn rejects_cycle_and_invalid_parent() {
        assert_eq!(
            [
                forest_depths(&[Some(1), Some(0)]),
                forest_depths(&[Some(2)])
            ],
            [None, None]
        );
    }
}
