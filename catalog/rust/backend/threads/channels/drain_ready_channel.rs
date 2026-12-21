//! Drain a bounded prefix of ready synchronous-channel values without waiting for new input.

use std::{
    num::NonZeroUsize,
    sync::mpsc::{Receiver, TryRecvError},
};

/// Reason a nonblocking drain stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadyStop {
    /// Item count reached caller limit.
    Limit,
    /// Channel temporarily contains no ready value.
    Empty,
    /// Channel is disconnected and drained.
    Disconnected,
    /// Batch storage failed before consuming another value.
    Capacity,
}

/// Nonblocking drain result.
#[derive(Debug, PartialEq, Eq)]
pub struct ReadyBatch<T> {
    /// Successfully received items in channel order.
    pub items: Vec<T>,
    /// Why collecting ended.
    pub stop: ReadyStop,
}

/// Drain currently ready values up to an inclusive item limit.
#[must_use]
pub fn drain_ready_channel<T>(receiver: &Receiver<T>, limit: NonZeroUsize) -> ReadyBatch<T> {
    let mut items = Vec::new();
    while items.len() < limit.get() {
        if items.try_reserve(1).is_err() {
            return ReadyBatch {
                items,
                stop: ReadyStop::Capacity,
            };
        }
        match receiver.try_recv() {
            Ok(value) => items.push(value),
            Err(TryRecvError::Empty) => {
                return ReadyBatch {
                    items,
                    stop: ReadyStop::Empty,
                };
            }
            Err(TryRecvError::Disconnected) => {
                return ReadyBatch {
                    items,
                    stop: ReadyStop::Disconnected,
                };
            }
        }
    }
    ReadyBatch {
        items,
        stop: ReadyStop::Limit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_ready_order_and_distinguishes_item_limit() {
        let (sender, receiver) = std::sync::mpsc::channel();
        for value in [1, 2, 3] {
            sender.send(value).expect("receiver open");
        }
        let limit = NonZeroUsize::new(2).expect("positive");
        assert_eq!(
            drain_ready_channel(&receiver, limit),
            ReadyBatch {
                items: vec![1, 2],
                stop: ReadyStop::Limit
            }
        );
        assert_eq!(
            drain_ready_channel(&receiver, limit),
            ReadyBatch {
                items: vec![3],
                stop: ReadyStop::Empty
            }
        );
    }

    #[test]
    fn drains_buffer_before_reporting_disconnection() {
        let (sender, receiver) = std::sync::mpsc::channel();
        sender.send(7).expect("open");
        drop(sender);
        assert_eq!(
            drain_ready_channel(&receiver, NonZeroUsize::new(2).expect("positive")),
            ReadyBatch {
                items: vec![7],
                stop: ReadyStop::Disconnected
            }
        );
    }
}
