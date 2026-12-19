//! Resolve subscribers using overlapping prefix subscriptions.
use std::collections::BTreeSet;

/// Returns each matching subscriber only once, in subscriber order.
/// An empty prefix subscribes to every topic.
#[must_use]
pub fn subscription_routes<'a, T: Eq, S: Ord>(
    topic: &[T],
    subscriptions: &'a [(Vec<T>, S)],
) -> BTreeSet<&'a S> {
    subscriptions
        .iter()
        .filter_map(|(prefix, subscriber)| topic.starts_with(prefix).then_some(subscriber))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlapping_subscriptions_deliver_once_per_recipient() {
        let subscriptions = [
            (vec!["a"], 1),
            (vec!["a", "b"], 1),
            (vec!["a"], 2),
            (vec!["b"], 3),
        ];
        assert_eq!(
            subscription_routes(&["a", "b"], &subscriptions),
            BTreeSet::from([&1, &2])
        );
    }
    #[test]
    fn catch_all_subscriber_receives_empty_topic() {
        let subscriptions = [(vec![], 1), (vec!["a"], 2)];
        assert_eq!(
            subscription_routes(&[], &subscriptions),
            BTreeSet::from([&1])
        );
    }
    #[test]
    fn longer_prefix_and_partial_segment_do_not_match() {
        let subscriptions = [(vec!["a", "b"], 1), (vec!["a-new"], 2)];
        assert_eq!(subscription_routes(&["a"], &subscriptions), BTreeSet::new());
    }
}
