//! A monotonic, sticky signal for draining or abandoning asynchronous work.

use tokio::sync::watch;

/// Requested shutdown phase ordered by severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ShutdownMode {
    /// Accept and process new work.
    Running,
    /// Close admission and finish accepted work.
    Drain,
    /// Discard remaining work and cancel active tasks.
    Abort,
}

/// A controller shared by shutdown decision makers.
#[derive(Debug, Clone)]
pub struct ShutdownTrigger(watch::Sender<ShutdownMode>);

impl ShutdownTrigger {
    /// Advances to draining unless shutdown already escalated to abort.
    pub fn drain(&self) {
        self.0.send_if_modified(|mode| {
            if *mode == ShutdownMode::Running {
                *mode = ShutdownMode::Drain;
                true
            } else {
                false
            }
        });
    }

    /// Advances to immediate cancellation.
    pub fn abort(&self) {
        self.0.send_if_modified(|mode| {
            let changed = *mode != ShutdownMode::Abort;
            *mode = ShutdownMode::Abort;
            changed
        });
    }
}

/// A subscriber that observes all shutdown requests, including late ones.
#[derive(Debug, Clone)]
pub struct ShutdownListener(watch::Receiver<ShutdownMode>);

impl ShutdownListener {
    /// Returns the current phase. Closing all controllers means abort.
    #[must_use]
    pub fn mode(&self) -> ShutdownMode {
        if self.0.has_changed().is_err() {
            ShutdownMode::Abort
        } else {
            *self.0.borrow()
        }
    }

    /// Waits until shutdown is requested or all controllers are dropped.
    pub async fn wait_for_shutdown(&mut self) -> ShutdownMode {
        let result = self.0.wait_for(|mode| *mode != ShutdownMode::Running).await;
        drop(result);
        self.mode()
    }

    /// Waits until shutdown escalates to abort or all controllers are dropped.
    pub async fn wait_for_abort(&mut self) {
        let _result = self.0.wait_for(|mode| *mode == ShutdownMode::Abort).await;
    }
}

/// Creates a running signal. Keep a controller alive until all drains complete.
#[must_use]
pub fn shutdown_signal() -> (ShutdownTrigger, ShutdownListener) {
    let (sender, receiver) = watch::channel(ShutdownMode::Running);
    (ShutdownTrigger(sender), ShutdownListener(receiver))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(flavor = "current_thread")]
    async fn drain_notifies_listeners_and_abort_is_terminal() {
        let (trigger, mut listener) = shutdown_signal();
        let mut late = listener.clone();
        assert_eq!(listener.mode(), ShutdownMode::Running);
        trigger.drain();
        assert_eq!(listener.wait_for_shutdown().await, ShutdownMode::Drain);
        assert_eq!(late.wait_for_shutdown().await, ShutdownMode::Drain);
        let mut abort = std::pin::pin!(listener.wait_for_abort());
        assert!(
            std::future::poll_fn(|cx| std::task::Poll::Ready(abort.as_mut().poll(cx).is_pending()))
                .await
        );
        trigger.abort();
        trigger.drain();
        abort.await;
        assert_eq!(late.mode(), ShutdownMode::Abort);
        assert_eq!(late.wait_for_shutdown().await, ShutdownMode::Abort);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dropping_trigger_after_drain_signals_abort() {
        let (trigger, mut listener) = shutdown_signal();
        trigger.drain();
        drop(trigger);
        assert_eq!(listener.mode(), ShutdownMode::Abort);
        assert_eq!(listener.wait_for_shutdown().await, ShutdownMode::Abort);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dropping_trigger_while_running_signals_abort() {
        let (trigger, mut listener) = shutdown_signal();
        drop(trigger);
        assert_eq!(listener.mode(), ShutdownMode::Abort);
        assert_eq!(listener.wait_for_shutdown().await, ShutdownMode::Abort);
    }
}
