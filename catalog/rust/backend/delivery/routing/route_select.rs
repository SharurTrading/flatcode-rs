//! Choose a route by longest matching segment prefix.
/// Returns the index of the longest route prefix, with input order resolving
/// ties. An empty prefix is a catch-all. Prefixes compare entire segments.
#[must_use]
pub fn route_select<T: Eq>(topic: &[T], routes: &[Vec<T>]) -> Option<usize> {
    routes
        .iter()
        .enumerate()
        .filter(|(_, prefix)| topic.starts_with(prefix))
        .min_by_key(|(_, prefix)| std::cmp::Reverse(prefix.len()))
        .map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn more_specific_prefix_overrides_general_route() {
        assert_eq!(
            route_select(
                &["orders", "created"],
                &[vec![], vec!["orders"], vec!["orders", "created"]]
            ),
            Some(2)
        );
    }
    #[test]
    fn equal_prefixes_keep_first_and_empty_route_matches_empty_topic() {
        assert_eq!(route_select(&["a"], &[vec!["a"], vec!["a"]]), Some(0));
        assert_eq!(route_select::<&str>(&[], &[vec![]]), Some(0));
    }
    #[test]
    fn segment_mismatch_cannot_match_by_partial_text() {
        assert_eq!(route_select(&["orders-old"], &[vec!["orders"]]), None);
        assert_eq!(route_select(&["a"], &[vec!["a", "b"]]), None);
    }
}
