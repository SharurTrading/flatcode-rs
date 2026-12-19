//! Audit observed adjacent state transitions.

use std::collections::BTreeSet;
/// Reports positions of the second state in forbidden transitions.
#[must_use]
pub fn allowed_transitions<T: Ord>(states: &[T], allowed: &[(T, T)]) -> Vec<usize> {
    let edges: BTreeSet<_> = allowed.iter().map(|(from, to)| (from, to)).collect();
    states
        .iter()
        .zip(states.iter().skip(1))
        .enumerate()
        .filter_map(|(index, pair)| (!edges.contains(&pair)).then_some(index.saturating_add(1)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_backward_and_unlisted_repeat() {
        assert_eq!(
            allowed_transitions(&["new", "ready", "ready", "new"], &[("new", "ready")]),
            vec![2, 3]
        );
    }

    #[test]
    fn singleton_has_no_transition() {
        assert_eq!(allowed_transitions(&["new"], &[]), Vec::new());
    }

    #[test]
    fn explicit_self_edge_permits_repeat() {
        assert_eq!(allowed_transitions(&[1, 1], &[(1, 1)]), Vec::new());
    }
}
