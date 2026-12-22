//! Named counters and gauges with a sorted snapshot for reporting.

use std::collections::BTreeMap;

/// One metric value in a snapshot.
///
/// The same name may hold a counter and a gauge at the same time; they are
/// independent series and both appear in a snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricValue {
    /// A monotonically increasing count, apart from explicit resets.
    Counter(u64),
    /// A point-in-time signed level.
    Gauge(i64),
}

/// A registry of counters and gauges keyed by name.
///
/// Counter and gauge namespaces are separate, so one name can hold both a
/// counter and a gauge. All arithmetic saturates instead of wrapping.
#[derive(Debug, Default)]
pub struct MetricsRegistry {
    counters: BTreeMap<String, u64>,
    gauges: BTreeMap<String, i64>,
}

impl MetricsRegistry {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `by` to the named counter, creating it at zero first if absent.
    ///
    /// Returns the new counter value. The sum saturates at `u64::MAX`.
    pub fn increment(&mut self, name: &str, by: u64) -> u64 {
        let value = self.counters.entry(name.to_owned()).or_insert(0);
        *value = value.saturating_add(by);
        *value
    }

    /// Sets the named gauge, creating it if absent.
    pub fn set_gauge(&mut self, name: &str, value: i64) {
        self.gauges.insert(name.to_owned(), value);
    }

    /// Adds `delta` to the named gauge, creating it at zero first if absent.
    ///
    /// Returns the new gauge value. The result saturates at the `i64` ends.
    pub fn adjust_gauge(&mut self, name: &str, delta: i64) -> i64 {
        let value = self.gauges.entry(name.to_owned()).or_insert(0);
        *value = value.saturating_add(delta);
        *value
    }

    /// Returns the named counter, or zero when it was never created.
    #[must_use]
    pub fn counter(&self, name: &str) -> u64 {
        self.counters.get(name).copied().unwrap_or(0)
    }

    /// Returns the named gauge, or zero when it was never created.
    #[must_use]
    pub fn gauge(&self, name: &str) -> i64 {
        self.gauges.get(name).copied().unwrap_or(0)
    }

    /// Returns every counter name in ascending order.
    #[must_use]
    pub fn counter_names(&self) -> Vec<&str> {
        self.counters.keys().map(String::as_str).collect()
    }

    /// Returns every gauge name in ascending order.
    #[must_use]
    pub fn gauge_names(&self) -> Vec<&str> {
        self.gauges.keys().map(String::as_str).collect()
    }

    /// Returns every metric sorted by name.
    ///
    /// When one name holds both kinds, its counter precedes its gauge.
    #[must_use]
    pub fn snapshot(&self) -> Vec<(String, MetricValue)> {
        let mut entries: Vec<(String, MetricValue)> =
            Vec::with_capacity(self.counters.len().saturating_add(self.gauges.len()));
        entries.extend(
            self.counters
                .iter()
                .map(|(name, value)| (name.clone(), MetricValue::Counter(*value))),
        );
        entries.extend(
            self.gauges
                .iter()
                .map(|(name, value)| (name.clone(), MetricValue::Gauge(*value))),
        );
        entries.sort_by(|left, right| {
            left.0
                .cmp(&right.0)
                .then_with(|| kind_rank(&left.1).cmp(&kind_rank(&right.1)))
        });
        entries
    }

    /// Resets the named counter to zero and returns its previous value.
    ///
    /// An absent counter returns zero and is not created.
    pub fn reset_counter(&mut self, name: &str) -> u64 {
        match self.counters.get_mut(name) {
            Some(value) => std::mem::take(value),
            None => 0,
        }
    }
}

fn kind_rank(value: &MetricValue) -> u8 {
    match value {
        MetricValue::Counter(_) => 0,
        MetricValue::Gauge(_) => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_metrics_read_as_zero() {
        let registry = MetricsRegistry::new();
        assert_eq!(registry.counter("requests"), 0);
        assert_eq!(registry.gauge("depth"), 0);
        assert_eq!(registry.snapshot(), Vec::new());
    }

    #[test]
    fn increment_creates_and_accumulates() {
        let mut registry = MetricsRegistry::new();
        assert_eq!(registry.increment("requests", 3), 3);
        assert_eq!(registry.increment("requests", 4), 7);
        assert_eq!(registry.counter("requests"), 7);
    }

    #[test]
    fn increment_saturates_at_u64_max() {
        let mut registry = MetricsRegistry::new();
        assert_eq!(registry.increment("requests", u64::MAX), u64::MAX);
        assert_eq!(registry.increment("requests", 1), u64::MAX);
    }

    #[test]
    fn gauge_set_and_adjust_saturates() {
        let mut registry = MetricsRegistry::new();
        registry.set_gauge("depth", 10);
        assert_eq!(registry.adjust_gauge("depth", -4), 6);
        assert_eq!(registry.adjust_gauge("fresh", 2), 2);
        registry.set_gauge("depth", i64::MAX);
        assert_eq!(registry.adjust_gauge("depth", 1), i64::MAX);
        registry.set_gauge("depth", i64::MIN);
        assert_eq!(registry.adjust_gauge("depth", -1), i64::MIN);
    }

    #[test]
    fn same_name_holds_counter_and_gauge_independently() {
        let mut registry = MetricsRegistry::new();
        registry.increment("queue", 5);
        registry.set_gauge("queue", -2);
        assert_eq!(registry.counter("queue"), 5);
        assert_eq!(registry.gauge("queue"), -2);
        assert_eq!(
            registry.snapshot(),
            vec![
                ("queue".to_owned(), MetricValue::Counter(5)),
                ("queue".to_owned(), MetricValue::Gauge(-2)),
            ]
        );
    }

    #[test]
    fn names_and_snapshot_are_sorted() {
        let mut registry = MetricsRegistry::new();
        registry.increment("zeta", 1);
        registry.increment("alpha", 2);
        registry.set_gauge("mid", 3);
        assert_eq!(registry.counter_names(), vec!["alpha", "zeta"]);
        assert_eq!(registry.gauge_names(), vec!["mid"]);
        let names: Vec<String> = registry
            .snapshot()
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert_eq!(names, vec!["alpha", "mid", "zeta"]);
    }

    #[test]
    fn reset_counter_returns_old_value_and_zeroes() {
        let mut registry = MetricsRegistry::new();
        registry.increment("requests", 9);
        assert_eq!(registry.reset_counter("requests"), 9);
        assert_eq!(registry.counter("requests"), 0);
        assert_eq!(registry.reset_counter("missing"), 0);
        assert_eq!(registry.counter_names(), vec!["requests"]);
    }
}
