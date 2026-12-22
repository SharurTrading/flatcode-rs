//! A global watermark gated by stream heartbeats rather than watermark advances.

use crate::heartbeat_tracker::HeartbeatTracker;
use crate::stream_watermarks::StreamWatermarks;
use std::collections::HashSet;
use std::hash::Hash;

/// Tracks per-stream watermarks and excludes silent streams globally.
///
/// Every advance also records a heartbeat for the stream — even one
/// whose watermark does not grow — because the heartbeat proves the
/// stream is alive, not that it made progress. The global watermark
/// is the smallest watermark among streams whose heartbeat is fresh;
/// a stream that has gone silent stops holding the global watermark
/// back, and is reported by
/// [`HeartbeatWatermark::silent_streams`] so the caller can notice
/// the gap the exclusion creates. This differs from gating on the
/// last advance: a live stream with no new data keeps gating, while
/// a dead stream that happened to advance recently does not gate once
/// its heartbeat goes stale.
///
/// ```
/// use app_components::heartbeat_watermark::HeartbeatWatermark;
/// let mut watermarks = HeartbeatWatermark::new();
/// watermarks.advance("fast", 100, 0);
/// watermarks.advance("slow", 10, 0);
/// assert_eq!(watermarks.global_watermark(5, 10), Some(10));
/// watermarks.advance("fast", 100, 20);
/// assert_eq!(watermarks.global_watermark(20, 10), Some(100));
/// assert_eq!(watermarks.silent_streams(20, 10), vec!["slow"]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct HeartbeatWatermark<K: Eq + Hash + Clone> {
    watermarks: StreamWatermarks<K>,
    heartbeats: HeartbeatTracker<K>,
    known_streams: HashSet<K>,
}

impl<K: Eq + Hash + Clone> Default for HeartbeatWatermark<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash + Clone> HeartbeatWatermark<K> {
    /// Creates a tracker with no streams.
    #[must_use]
    pub fn new() -> Self {
        Self {
            watermarks: StreamWatermarks::new(),
            heartbeats: HeartbeatTracker::new(),
            known_streams: HashSet::new(),
        }
    }

    /// Offers `watermark_tick` for `stream` as of `now_tick`.
    ///
    /// Records a heartbeat either way. Returns whether the stream's
    /// watermark grew, following the underlying forward-only rule.
    pub fn advance(&mut self, stream: K, watermark_tick: u64, now_tick: u64) -> bool {
        self.known_streams.insert(stream.clone());
        self.heartbeats.beat(stream.clone(), now_tick);
        self.watermarks.advance(stream, watermark_tick, now_tick)
    }

    /// Returns the smallest watermark among heartbeat-fresh streams.
    ///
    /// A stream is fresh when its heartbeat age at `now_tick` is at
    /// most `idle_timeout_ticks`. Returns `None` when no stream is
    /// fresh, rather than a watermark no live stream confirmed.
    #[must_use]
    pub fn global_watermark(&self, now_tick: u64, idle_timeout_ticks: u64) -> Option<u64> {
        self.known_streams
            .iter()
            .filter(|stream| self.is_fresh(stream, now_tick, idle_timeout_ticks))
            .filter_map(|stream| self.watermarks.stream_watermark(stream))
            .min()
    }

    /// Returns streams whose heartbeat is stale, in unspecified order.
    #[must_use]
    pub fn silent_streams(&self, now_tick: u64, idle_timeout_ticks: u64) -> Vec<K> {
        self.heartbeats.stale_keys(now_tick, idle_timeout_ticks)
    }

    /// Returns a stream's watermark, or `None` if it never advanced.
    #[must_use]
    pub fn stream_watermark(&self, stream: &K) -> Option<u64> {
        self.watermarks.stream_watermark(stream)
    }

    /// Forgets a stream entirely, returning whether it was tracked.
    pub fn remove(&mut self, stream: &K) -> bool {
        let was_known = self.known_streams.remove(stream);
        self.watermarks.remove(stream);
        self.heartbeats.remove(stream);
        was_known
    }

    /// Returns how many streams have ever advanced and not been removed.
    #[must_use]
    pub fn known_count(&self) -> usize {
        self.known_streams.len()
    }

    fn is_fresh(&self, stream: &K, now_tick: u64, idle_timeout_ticks: u64) -> bool {
        match self.heartbeats.age_ticks(stream, now_tick) {
            Some(age_ticks) => age_ticks <= idle_timeout_ticks,
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn global_watermark_is_the_minimum_across_fresh_streams() {
        let mut watermarks = HeartbeatWatermark::new();
        assert_eq!(watermarks.global_watermark(0, 10), None);
        assert!(watermarks.advance("a", 30, 0));
        assert!(watermarks.advance("b", 12, 0));
        assert_eq!(watermarks.global_watermark(0, 10), Some(12));
        assert_eq!(watermarks.stream_watermark(&"a"), Some(30));
        assert_eq!(watermarks.known_count(), 2);
    }

    #[test]
    fn a_silent_stream_stops_gating_and_is_reported() {
        let mut watermarks = HeartbeatWatermark::new();
        watermarks.advance("live", 50, 0);
        watermarks.advance("dead", 5, 0);
        // Only "live" heartbeats again; "dead" goes stale after 10 ticks.
        assert!(!watermarks.advance("live", 50, 20));
        assert_eq!(watermarks.global_watermark(20, 10), Some(50));
        assert_eq!(watermarks.silent_streams(20, 10), vec!["dead"]);
    }

    #[test]
    fn a_heartbeat_without_progress_keeps_gating() {
        let mut watermarks = HeartbeatWatermark::new();
        watermarks.advance("busy", 80, 0);
        watermarks.advance("idle", 7, 0);
        // An equal watermark grows nothing but proves liveness.
        assert!(!watermarks.advance("idle", 7, 100));
        assert!(!watermarks.advance("busy", 80, 100));
        assert_eq!(watermarks.global_watermark(100, 10), Some(7));
        assert_eq!(watermarks.silent_streams(100, 10).len(), 0);
    }

    #[test]
    fn backward_watermarks_change_nothing_but_still_heartbeat() {
        let mut watermarks = HeartbeatWatermark::new();
        assert!(watermarks.advance("a", 40, 0));
        assert!(!watermarks.advance("a", 15, 30));
        assert_eq!(watermarks.stream_watermark(&"a"), Some(40));
        // The backward offer at tick 30 still proved the stream alive.
        assert_eq!(watermarks.global_watermark(35, 10), Some(40));
    }

    #[test]
    fn no_fresh_streams_means_no_global_watermark() {
        let mut watermarks = HeartbeatWatermark::new();
        watermarks.advance("a", 9, 0);
        assert_eq!(watermarks.global_watermark(11, 10), None);
        assert_eq!(watermarks.global_watermark(10, 10), Some(9));
    }

    #[test]
    fn remove_forgets_the_watermark_and_the_heartbeat() {
        let mut watermarks = HeartbeatWatermark::new();
        watermarks.advance("a", 3, 0);
        watermarks.advance("b", 8, 0);
        assert!(watermarks.remove(&"a"));
        assert!(!watermarks.remove(&"a"));
        assert_eq!(watermarks.stream_watermark(&"a"), None);
        assert_eq!(watermarks.global_watermark(0, 10), Some(8));
        assert_eq!(watermarks.known_count(), 1);
        assert!(watermarks.silent_streams(1_000, 10).contains(&"b"));
    }
}
