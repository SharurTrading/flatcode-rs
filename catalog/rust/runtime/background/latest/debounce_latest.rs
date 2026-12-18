//! Wait for a quiet period in a stream of revisioned submissions.

use std::{future::Future, sync::Arc};

use crate::revision_mailbox::{Revision, RevisionReceiver};

/// Returns the latest value after a deadline completes without new input.
///
/// Each new revision restarts the deadline by calling `quiet_period` again.
/// Pass `|| tokio::time::sleep(duration)` for a trailing debounce. If the
/// publisher closes, the last observed input is returned immediately. Calling
/// this function again waits for a new input; an unseen initial value is
/// considered a submission. Cancellation marks any already sampled revisions
/// as seen and does not restore them.
pub async fn debounce_latest<T, F>(
    input: &mut RevisionReceiver<T>,
    mut quiet_period: impl FnMut() -> F,
) -> Option<Arc<Revision<T>>>
where
    F: Future<Output = ()>,
{
    if input.changed().await.is_err() {
        return None;
    }
    loop {
        let revision = input.borrow_and_update().clone();
        tokio::select! {
            biased;
            changed = input.changed() => {
                if changed.is_err() {
                    return revision;
                }
            }
            () = quiet_period() => return revision,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::revision_mailbox::revision_mailbox;

    #[tokio::test(flavor = "current_thread")]
    async fn returns_latest_revision_after_quiet_period() {
        let (mut publisher, mut input) = revision_mailbox();
        publisher
            .submit("first")
            .expect("receiver accepts new revision");
        publisher
            .submit("latest")
            .expect("receiver accepts new revision");
        let latest = debounce_latest(&mut input, || std::future::ready(()))
            .await
            .expect("publisher supplied a revision");
        assert_eq!(latest.value, "latest");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn closing_input_releases_latest_pending_revision() {
        let (mut publisher, mut input) = revision_mailbox();
        publisher
            .submit("pending")
            .expect("receiver accepts new revision");
        let debounce = debounce_latest(&mut input, std::future::pending);
        tokio::pin!(debounce);
        assert!(
            std::future::poll_fn(|cx| std::task::Poll::Ready(
                debounce.as_mut().poll(cx).is_pending()
            ))
            .await
        );
        publisher
            .submit("replacement")
            .expect("receiver accepts new revision");
        assert!(
            std::future::poll_fn(|cx| std::task::Poll::Ready(
                debounce.as_mut().poll(cx).is_pending()
            ))
            .await
        );
        drop(publisher);
        assert_eq!(
            debounce
                .await
                .expect("closing input releases latest revision")
                .value,
            "replacement"
        );
    }
}
