//! Decide whether a causally tagged event can be applied next.

use crate::version_vector::CausalOrder;
pub use crate::version_vector::VersionVector;

/// Returns the counter `applied` expects next from `origin`.
///
/// This is `applied`'s counter for `origin` plus one, or `None` when that
/// counter is already `u64::MAX` and no next event from `origin` can exist.
#[must_use]
pub fn next_expected<A: Ord + Clone>(applied: &VersionVector<A>, origin: &A) -> Option<u64> {
    applied.counter(origin).checked_add(1)
}

/// Returns whether an event from `origin` carrying `event_vector` is causally
/// ready to apply on top of `applied`.
///
/// The classic causal-delivery rule: the event must be the next one from its
/// origin (`event_vector[origin] == applied[origin] + 1`) and every other actor's
/// counter in `event_vector` must already be covered by `applied`
/// (`event_vector[actor] <= applied[actor]`, with missing counters read as zero
/// by [`VersionVector`]). An already-applied event, a gap from the origin, or an
/// unmet dependency on another actor all make the event not ready.
///
/// `VersionVector` offers no actor iteration, so the second half is expressed
/// through its causal comparison: clone `applied`, advance `origin` once, and
/// require `event_vector` to be causally before or equal to that ceiling while
/// matching it exactly at `origin`. When `origin`'s counter is exhausted, no
/// event from it is ready.
///
/// ```
/// use app_components::causal_ready::{VersionVector, event_is_ready, next_expected};
/// let applied = VersionVector::default();
/// let mut event = VersionVector::default();
/// event.advance(&"node-a");
/// assert_eq!(next_expected(&applied, &"node-a"), Some(1));
/// assert!(event_is_ready(&applied, &"node-a", &event));
/// ```
#[must_use]
pub fn event_is_ready<A: Ord + Clone>(
    applied: &VersionVector<A>,
    origin: &A,
    event_vector: &VersionVector<A>,
) -> bool {
    let mut ceiling = applied.clone();
    if ceiling.advance(origin).is_none() {
        return false;
    }
    event_vector.counter(origin) == ceiling.counter(origin)
        && matches!(
            event_vector.compare(&ceiling),
            CausalOrder::Before | CausalOrder::Equal
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_event_from_the_origin_is_ready() {
        let applied = vector(&[("a", 2), ("b", 1)]);
        let event = vector(&[("a", 3), ("b", 1)]);
        assert!(event_is_ready(&applied, &"a", &event));
        assert_eq!(next_expected(&applied, &"a"), Some(3));
    }

    #[test]
    fn the_first_event_from_an_unseen_origin_is_ready() {
        let applied = vector(&[("b", 4)]);
        let event = vector(&[("a", 1), ("b", 4)]);
        assert!(event_is_ready(&applied, &"a", &event));
        assert_eq!(next_expected(&applied, &"a"), Some(1));
        assert_eq!(next_expected(&VersionVector::default(), &"a"), Some(1));
    }

    #[test]
    fn a_gap_from_the_origin_is_not_ready() {
        let applied = vector(&[("a", 1)]);
        let event = vector(&[("a", 3)]);
        assert!(!event_is_ready(&applied, &"a", &event));
    }

    #[test]
    fn a_missing_dependency_is_not_ready() {
        let applied = vector(&[("a", 1), ("b", 1)]);
        let event = vector(&[("a", 2), ("b", 2)]);
        assert!(!event_is_ready(&applied, &"a", &event));
        let caught_up = vector(&[("a", 1), ("b", 2)]);
        assert!(event_is_ready(&caught_up, &"a", &event));
    }

    #[test]
    fn an_already_applied_event_is_not_ready_again() {
        let applied = vector(&[("a", 2), ("b", 1)]);
        let duplicate = vector(&[("a", 2), ("b", 1)]);
        assert!(!event_is_ready(&applied, &"a", &duplicate));
        let older = vector(&[("a", 1), ("b", 1)]);
        assert!(!event_is_ready(&applied, &"a", &older));
    }

    #[test]
    fn dependencies_below_the_applied_vector_are_satisfied() {
        let applied = vector(&[("a", 1), ("b", 5), ("c", 3)]);
        let event = vector(&[("a", 2), ("b", 2), ("c", 3)]);
        assert!(event_is_ready(&applied, &"a", &event));
    }

    #[test]
    fn an_exhausted_origin_counter_has_no_next_event() {
        let applied = vector(&[("a", u64::MAX)]);
        assert_eq!(next_expected(&applied, &"a"), None);
        assert!(!event_is_ready(&applied, &"a", &applied));
    }

    fn vector(counters: &[(&'static str, u64)]) -> VersionVector<&'static str> {
        let mut vector = VersionVector::default();
        for (actor, counter) in counters {
            vector.observe(actor, *counter);
        }
        vector
    }
}
