//! A sleeper for tests that records each request without really waiting.

use std::{
    sync::{Arc, Mutex, PoisonError},
    task::Poll,
    time::Duration,
};

/// Records requested sleep durations and resolves them immediately.
///
/// Clones share one recording, so a test can hand a clone to the code
/// under test and assert on the original. Each sleep still yields to the
/// executor once, so awaiting code observes a suspension point exactly
/// where a real sleep would suspend, but no wall-clock time passes. The
/// yield is a plain task wake, so any executor can drive these futures.
#[derive(Debug, Clone, Default)]
pub struct FakeSleeper {
    recorded: Arc<Mutex<Vec<Duration>>>,
}

impl FakeSleeper {
    /// Creates a sleeper with nothing recorded yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records `duration` and returns after one executor yield.
    pub async fn sleep(&self, duration: Duration) {
        self.lock_recorded().push(duration);
        yield_once().await;
    }

    /// Records each duration in order, as sequential sleeps would.
    pub async fn sleep_all(&self, durations: &[Duration]) {
        for duration in durations {
            self.sleep(*duration).await;
        }
    }

    /// Returns every requested duration in request order.
    #[must_use]
    pub fn recorded(&self) -> Vec<Duration> {
        self.lock_recorded().clone()
    }

    /// Returns the sum of requested durations as if they were awaited.
    ///
    /// The sum saturates at [`Duration::MAX`] instead of overflowing.
    #[must_use]
    pub fn total_requested(&self) -> Duration {
        self.lock_recorded()
            .iter()
            .fold(Duration::ZERO, |total, duration| {
                total.checked_add(*duration).unwrap_or(Duration::MAX)
            })
    }

    /// Returns how many sleeps were requested.
    #[must_use]
    pub fn call_count(&self) -> usize {
        self.lock_recorded().len()
    }

    /// Forgets every recorded sleep, including through other clones.
    pub fn clear(&self) {
        self.lock_recorded().clear();
    }

    fn lock_recorded(&self) -> std::sync::MutexGuard<'_, Vec<Duration>> {
        self.recorded.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

// Wakes the current task and returns pending once, then completes, so a
// sleep suspends exactly once without naming a concrete executor.
async fn yield_once() {
    let mut yielded = false;
    std::future::poll_fn(|context| {
        if yielded {
            Poll::Ready(())
        } else {
            yielded = true;
            context.waker().wake_by_ref();
            Poll::Pending
        }
    })
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;

    // The yield inside each sleep wakes its own task, so re-polling with
    // a no-op waker always reaches completion without an executor crate.
    fn block_on<F: Future<Output = ()>>(future: F) {
        let mut future = std::pin::pin!(future);
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        loop {
            if future.as_mut().poll(&mut context).is_ready() {
                break;
            }
        }
    }

    #[test]
    fn sleeps_are_recorded_in_request_order() {
        block_on(async {
            let sleeper = FakeSleeper::new();
            sleeper.sleep(Duration::from_millis(30)).await;
            sleeper.sleep(Duration::from_millis(10)).await;
            assert_eq!(
                sleeper.recorded(),
                [Duration::from_millis(30), Duration::from_millis(10)]
            );
            assert_eq!(sleeper.call_count(), 2);
        });
    }

    #[test]
    fn total_requested_sums_every_sleep() {
        block_on(async {
            let sleeper = FakeSleeper::new();
            assert_eq!(sleeper.total_requested(), Duration::ZERO);
            sleeper.sleep(Duration::from_millis(30)).await;
            sleeper.sleep(Duration::from_secs(2)).await;
            assert_eq!(sleeper.total_requested(), Duration::from_millis(2_030));
        });
    }

    #[test]
    fn clear_forgets_every_recording() {
        block_on(async {
            let sleeper = FakeSleeper::new();
            sleeper.sleep(Duration::from_millis(5)).await;
            sleeper.clear();
            assert_eq!(sleeper.recorded(), Vec::<Duration>::new());
            assert_eq!(sleeper.call_count(), 0);
            assert_eq!(sleeper.total_requested(), Duration::ZERO);
            sleeper.sleep(Duration::from_millis(1)).await;
            assert_eq!(sleeper.recorded(), [Duration::from_millis(1)]);
        });
    }

    #[test]
    fn clones_share_one_recording() {
        block_on(async {
            let sleeper = FakeSleeper::new();
            let clone = sleeper.clone();
            clone.sleep(Duration::from_millis(4)).await;
            sleeper.sleep(Duration::from_millis(6)).await;
            assert_eq!(
                clone.recorded(),
                [Duration::from_millis(4), Duration::from_millis(6)]
            );
            clone.clear();
            assert_eq!(sleeper.call_count(), 0);
        });
    }

    #[test]
    fn sleep_all_records_each_duration_in_order() {
        block_on(async {
            let sleeper = FakeSleeper::default();
            sleeper
                .sleep_all(&[Duration::from_millis(1), Duration::from_millis(2)])
                .await;
            sleeper.sleep_all(&[]).await;
            assert_eq!(
                sleeper.recorded(),
                [Duration::from_millis(1), Duration::from_millis(2)]
            );
            assert_eq!(sleeper.total_requested(), Duration::from_millis(3));
        });
    }
}
