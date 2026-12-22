//! Forward-only per-stream watermarks and their active global minimum.

use std::collections::HashMap;
use std::hash::Hash;

/// One stream's watermark and the tick it last advanced (or repeated).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StreamWatermark {
    watermark_tick: u64,
    last_advance_tick: u64,
}

/// Tracks one forward-only watermark per stream.
///
/// A backward watermark is ignored entirely: neither the watermark nor
/// the last-advance tick changes. A forward or equal watermark updates
/// the last-advance tick, which is what keeps a stream "active" for the
/// global watermark. A stream is active at `now_tick` when its
/// last-advance tick is within the caller's idle timeout, measured with
/// saturating subtraction so a future tick reads as just advanced.
#[derive(Debug, Default)]
pub struct StreamWatermarks<K: Eq + Hash + Clone> {
    streams: HashMap<K, StreamWatermark>,
}

impl<K: Eq + Hash + Clone> StreamWatermarks<K> {
    /// Creates a tracker with no streams.
    #[must_use]
    pub fn new() -> Self {
        Self {
            streams: HashMap::new(),
        }
    }

    /// Offers `watermark_tick` for `stream` as of `now_tick`.
    ///
    /// Returns whether the stream's watermark grew: a first watermark
    /// and any larger watermark grow it. An equal watermark returns
    /// `false` but still refreshes the last-advance tick; a smaller
    /// watermark returns `false` and changes nothing.
    pub fn advance(&mut self, stream: K, watermark_tick: u64, now_tick: u64) -> bool {
        match self.streams.get_mut(&stream) {
            Some(entry) if watermark_tick > entry.watermark_tick => {
                entry.watermark_tick = watermark_tick;
                entry.last_advance_tick = now_tick;
                true
            }
            Some(entry) if watermark_tick == entry.watermark_tick => {
                entry.last_advance_tick = now_tick;
                false
            }
            Some(_) => false,
            None => {
                self.streams.insert(
                    stream,
                    StreamWatermark {
                        watermark_tick,
                        last_advance_tick: now_tick,
                    },
                );
                true
            }
        }
    }

    /// Returns the smallest watermark among streams active at `now_tick`.
    ///
    /// A stream is active when `now_tick - last_advance_tick` (saturating)
    /// is at most `idle_timeout_ticks`. Returns `None` when no stream is
    /// active, rather than a watermark some idle stream never confirmed.
    #[must_use]
    pub fn global_watermark(&self, now_tick: u64, idle_timeout_ticks: u64) -> Option<u64> {
        self.streams
            .values()
            .filter(|entry| Self::is_active(entry, now_tick, idle_timeout_ticks))
            .map(|entry| entry.watermark_tick)
            .min()
    }

    /// Forgets a stream, returning whether it was tracked.
    pub fn remove(&mut self, stream: &K) -> bool {
        self.streams.remove(stream).is_some()
    }

    /// Returns a stream's watermark, or `None` if it never advanced.
    #[must_use]
    pub fn stream_watermark(&self, stream: &K) -> Option<u64> {
        self.streams.get(stream).map(|entry| entry.watermark_tick)
    }

    /// Returns how many streams are active at `now_tick` within
    /// `idle_timeout_ticks` of their last advance.
    #[must_use]
    pub fn active_count(&self, now_tick: u64, idle_timeout_ticks: u64) -> usize {
        self.streams
            .values()
            .filter(|entry| Self::is_active(entry, now_tick, idle_timeout_ticks))
            .count()
    }

    fn is_active(entry: &StreamWatermark, now_tick: u64, idle_timeout_ticks: u64) -> bool {
        now_tick.saturating_sub(entry.last_advance_tick) <= idle_timeout_ticks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_and_forward_advances_grow_the_watermark() {
        let mut watermarks = StreamWatermarks::new();
        assert_eq!(watermarks.stream_watermark(&"a"), None);
        assert!(watermarks.advance("a", 10, 100));
        assert_eq!(watermarks.stream_watermark(&"a"), Some(10));
        assert!(watermarks.advance("a", 25, 110));
        assert_eq!(watermarks.stream_watermark(&"a"), Some(25));
    }

    #[test]
    fn backward_watermark_is_ignored_including_its_tick() {
        let mut watermarks = StreamWatermarks::new();
        assert!(watermarks.advance("a", 25, 100));
        assert!(!watermarks.advance("a", 24, 200));
        assert_eq!(watermarks.stream_watermark(&"a"), Some(25));
        // The ignored tick did not refresh activity: age is from 100.
        assert_eq!(watermarks.active_count(200, 50), 0);
        assert_eq!(watermarks.global_watermark(200, 50), None);
    }

    #[test]
    fn equal_watermark_refreshes_activity_without_growing() {
        let mut watermarks = StreamWatermarks::new();
        assert!(watermarks.advance("a", 25, 100));
        assert!(!watermarks.advance("a", 25, 190));
        assert_eq!(watermarks.stream_watermark(&"a"), Some(25));
        assert_eq!(watermarks.active_count(200, 50), 1);
        assert_eq!(watermarks.global_watermark(200, 50), Some(25));
    }

    #[test]
    fn global_watermark_is_the_minimum_over_active_streams_only() {
        let mut watermarks = StreamWatermarks::new();
        watermarks.advance("slow", 10, 0);
        watermarks.advance("fast", 90, 95);
        watermarks.advance("mid", 40, 90);
        // At tick 100 with timeout 20 only "fast" and "mid" are active.
        assert_eq!(watermarks.active_count(100, 20), 2);
        assert_eq!(watermarks.global_watermark(100, 20), Some(40));
        // With a wide timeout the idle slow stream holds the minimum back.
        assert_eq!(watermarks.global_watermark(100, 200), Some(10));
    }

    #[test]
    fn no_active_streams_means_no_global_watermark() {
        let mut watermarks: StreamWatermarks<&str> = StreamWatermarks::new();
        assert_eq!(watermarks.global_watermark(0, 10), None);
        assert_eq!(watermarks.active_count(0, 10), 0);
        watermarks.advance("a", 5, 0);
        assert_eq!(watermarks.global_watermark(100, 10), None);
        assert_eq!(watermarks.active_count(100, 10), 0);
        assert_eq!(watermarks.stream_watermark(&"a"), Some(5));
    }

    #[test]
    fn idle_timeout_boundary_is_still_active_and_future_ticks_count_as_fresh() {
        let mut watermarks = StreamWatermarks::new();
        watermarks.advance("a", 5, 50);
        assert_eq!(watermarks.active_count(60, 10), 1);
        assert_eq!(watermarks.active_count(61, 10), 0);
        // A last-advance tick in the future saturates to an age of zero.
        watermarks.advance("a", 6, 500);
        assert_eq!(watermarks.active_count(60, 0), 1);
        assert_eq!(watermarks.global_watermark(60, 0), Some(6));
    }

    #[test]
    fn remove_forgets_a_stream_and_lifts_the_global_watermark() {
        let mut watermarks = StreamWatermarks::new();
        watermarks.advance("a", 5, 0);
        watermarks.advance("b", 50, 0);
        assert_eq!(watermarks.global_watermark(0, 10), Some(5));
        assert!(watermarks.remove(&"a"));
        assert!(!watermarks.remove(&"a"));
        assert_eq!(watermarks.stream_watermark(&"a"), None);
        assert_eq!(watermarks.global_watermark(0, 10), Some(50));
    }
}
