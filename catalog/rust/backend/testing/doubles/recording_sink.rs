//! Record every item a test hands to a sink for later assertion.

/// A sink double that keeps every recorded item in order.
///
/// Recorded items grow without bound until `clear` or `take_recorded`,
/// which is acceptable for a test double but not for production sinks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordingSink<T> {
    recorded: Vec<T>,
}

impl<T> RecordingSink<T> {
    /// Create an empty recording sink.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            recorded: Vec::new(),
        }
    }

    /// Record one item.
    pub fn record(&mut self, item: T) {
        self.recorded.push(item);
    }

    /// Record every item from `items`, in iteration order.
    pub fn record_all(&mut self, items: impl IntoIterator<Item = T>) {
        self.recorded.extend(items);
    }

    /// Borrow all recorded items in recording order.
    #[must_use]
    pub fn recorded(&self) -> &[T] {
        &self.recorded
    }

    /// Take all recorded items, leaving the sink empty.
    #[must_use]
    pub fn take_recorded(&mut self) -> Vec<T> {
        std::mem::take(&mut self.recorded)
    }

    /// Return the most recently recorded item, if any.
    #[must_use]
    pub fn last(&self) -> Option<&T> {
        self.recorded.last()
    }

    /// Return how many items have been recorded.
    #[must_use]
    pub fn count(&self) -> usize {
        self.recorded.len()
    }

    /// Discard all recorded items.
    pub fn clear(&mut self) {
        self.recorded.clear();
    }
}

impl<T> Default for RecordingSink<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_sink_is_empty() {
        let sink = RecordingSink::<u8>::new();
        assert_eq!(sink.count(), 0);
        assert_eq!(sink.recorded(), &[] as &[u8]);
        assert_eq!(sink.last(), None);
        let by_default = RecordingSink::<u8>::default();
        assert_eq!(by_default.count(), 0);
    }

    #[test]
    fn records_items_in_order() {
        let mut sink = RecordingSink::new();
        sink.record(10_u8);
        sink.record(20);
        sink.record(30);
        assert_eq!(sink.recorded(), [10, 20, 30]);
        assert_eq!(sink.count(), 3);
        assert_eq!(sink.last(), Some(&30));
    }

    #[test]
    fn record_all_appends_in_iteration_order() {
        let mut sink = RecordingSink::new();
        sink.record(1_u16);
        sink.record_all([2, 3, 4]);
        sink.record_all(Vec::new());
        assert_eq!(sink.recorded(), [1, 2, 3, 4]);
        assert_eq!(sink.count(), 4);
    }

    #[test]
    fn take_recorded_returns_items_and_empties_sink() {
        let mut sink = RecordingSink::new();
        sink.record_all([5_u8, 6]);
        assert_eq!(sink.take_recorded(), [5, 6]);
        assert_eq!(sink.count(), 0);
        assert_eq!(sink.last(), None);
        assert_eq!(sink.take_recorded(), Vec::<u8>::new());
        sink.record(7);
        assert_eq!(sink.recorded(), [7]);
    }

    #[test]
    fn clear_discards_without_returning_items() {
        let mut sink = RecordingSink::new();
        sink.record_all([1_u8, 2, 3]);
        sink.clear();
        assert_eq!(sink.count(), 0);
        assert_eq!(sink.recorded(), &[] as &[u8]);
        sink.clear();
        assert_eq!(sink.count(), 0);
    }

    #[test]
    fn records_owned_values_for_later_assertion() {
        let mut sink = RecordingSink::new();
        sink.record(String::from("first"));
        sink.record(String::from("second"));
        assert_eq!(sink.last().map(String::as_str), Some("second"));
        assert_eq!(
            sink.take_recorded(),
            [String::from("first"), String::from("second")]
        );
    }
}
