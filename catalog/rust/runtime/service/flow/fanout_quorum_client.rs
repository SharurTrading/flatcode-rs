//! Collect replica replies until enough of them agree.
//!
//! Each reply arrives on its own oneshot receiver. Values are gathered
//! as they land and checked with [`quorum_value`] after every arrival,
//! so the caller can stop as soon as a quorum agrees instead of waiting
//! for the slowest replica.

use std::future::Future;

use tokio::{sync::oneshot, task::JoinSet};

use crate::quorum_value::quorum_value;

/// Returns the first reply value supported by at least `quorum` receivers.
///
/// Each receiver is owned by a joined task; receivers whose senders
/// dropped without replying simply contribute nothing. The winner is
/// cloned from the collected replies (see [`quorum_value`] for which
/// value wins). Returning or cancelling the collection aborts all
/// remaining receiver tasks and drops their receivers. Nothing is
/// spawned, and `None` is returned at once, when `quorum` is zero or
/// larger than the number of receivers.
///
/// `deadline` races the whole collection; collection is biased first,
/// so a quorum reached at the same moment the deadline fires still
/// wins. `None` also results when the deadline fires first or when
/// every sender finishes without a quorum.
///
/// # Panics
/// Requires an active Tokio runtime when at least one receiver may be
/// polled.
pub async fn quorum_collect<R>(
    receivers: Vec<oneshot::Receiver<R>>,
    quorum: usize,
    deadline: impl Future<Output = ()>,
) -> Option<R>
where
    R: Clone + Eq + Send + 'static,
{
    if quorum == 0 || quorum > receivers.len() {
        return None;
    }
    let mut replies = JoinSet::new();
    for receiver in receivers {
        replies.spawn(receiver);
    }
    let collect = async move {
        let mut collected: Vec<R> = Vec::new();
        while let Some(reply) = replies.join_next().await {
            if let Ok(Ok(value)) = reply {
                collected.push(value);
                if let Some(winner) = quorum_value(&collected, quorum) {
                    return Some(winner.clone());
                }
            }
        }
        None
    };
    tokio::pin!(collect);
    tokio::pin!(deadline);
    tokio::select! {
        biased;
        winner = &mut collect => winner,
        () = &mut deadline => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply_channels<R>(count: usize) -> (Vec<oneshot::Sender<R>>, Vec<oneshot::Receiver<R>>) {
        let mut senders = Vec::new();
        let mut receivers = Vec::new();
        for _ in 0..count {
            let (sender, receiver) = oneshot::channel();
            senders.push(sender);
            receivers.push(receiver);
        }
        (senders, receivers)
    }

    #[tokio::test(flavor = "current_thread")]
    async fn two_agreeing_replies_reach_a_quorum_of_two() {
        let (senders, receivers) = reply_channels(3);
        for (index, sender) in senders.into_iter().enumerate() {
            let value = if index == 2 { "b" } else { "a" };
            sender.send(value).expect("receiver is forwarded");
        }
        assert_eq!(
            quorum_collect(receivers, 2, std::future::pending()).await,
            Some("a")
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn returns_as_soon_as_the_quorum_agrees_without_the_last_reply() {
        let (mut senders, receivers) = reply_channels(3);
        let mut held_sender = senders.pop().expect("three senders");
        for sender in senders {
            sender.send(9).expect("receiver is forwarded");
        }
        // The third reply never arrives, yet the quorum already decided.
        assert_eq!(
            quorum_collect(receivers, 2, std::future::pending()).await,
            Some(9)
        );
        tokio::time::timeout(std::time::Duration::from_secs(1), held_sender.closed())
            .await
            .expect("abandoned receiver closes");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn ready_deadline_returns_none_before_any_reply() {
        let (senders, receivers) = reply_channels::<i32>(2);
        assert_eq!(
            quorum_collect(receivers, 1, std::future::ready(())).await,
            None
        );
        for mut sender in senders {
            tokio::time::timeout(std::time::Duration::from_secs(1), sender.closed())
                .await
                .expect("receiver closes at the deadline");
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn all_senders_dropped_without_replies_returns_none() {
        let (senders, receivers) = reply_channels::<i32>(3);
        drop(senders);
        assert_eq!(
            quorum_collect(receivers, 2, std::future::pending()).await,
            None
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn disagreeing_replies_never_reach_the_quorum() {
        let (senders, receivers) = reply_channels(3);
        for (value, sender) in (1_i32..).zip(senders) {
            sender.send(value).expect("receiver is forwarded");
        }
        assert_eq!(
            quorum_collect(receivers, 2, std::future::pending()).await,
            None
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dropped_sender_is_ignored_when_the_rest_agree() {
        let (mut senders, receivers) = reply_channels(3);
        let silent_sender = senders.remove(0);
        drop(silent_sender);
        for sender in senders {
            sender.send("agreed").expect("receiver is forwarded");
        }
        assert_eq!(
            quorum_collect(receivers, 2, std::future::pending()).await,
            Some("agreed")
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn zero_quorum_returns_none_and_drops_the_receivers() {
        let (senders, receivers) = reply_channels(1);
        assert_eq!(
            quorum_collect(receivers, 0, std::future::pending()).await,
            None
        );
        let sender = senders.into_iter().next().expect("one sender");
        assert!(sender.send(1).is_err());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn quorum_above_the_receiver_count_returns_none_at_once() {
        let (senders, receivers) = reply_channels(2);
        assert_eq!(
            quorum_collect(receivers, 3, std::future::pending()).await,
            None
        );
        for sender in senders {
            assert!(sender.send(1).is_err());
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn quorum_of_one_returns_the_only_reply() {
        let (senders, receivers) = reply_channels(2);
        let mut senders = senders.into_iter();
        senders
            .next()
            .expect("first sender")
            .send("only")
            .expect("receiver is forwarded");
        drop(senders);
        assert_eq!(
            quorum_collect(receivers, 1, std::future::pending()).await,
            Some("only")
        );
    }
}
