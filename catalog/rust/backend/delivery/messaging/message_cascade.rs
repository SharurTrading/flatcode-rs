//! Budgeted breadth-first processing of messages with generated follow-ups.

use std::collections::VecDeque;

/// Status after processing up to the supplied message budget.
#[derive(Debug, PartialEq, Eq)]
pub struct CascadeReport {
    /// Messages successfully handled during this invocation.
    pub handled: usize,
    /// Messages still in the queue.
    pub pending: usize,
}

/// The first rejected message and progress made before it.
#[derive(Debug, PartialEq, Eq)]
pub struct CascadeFailure<E> {
    /// Messages successfully handled before the rejection.
    pub handled: usize,
    /// Handler's reason for rejecting the current head message.
    pub error: E,
}

/// Processes queued messages, appending each successful handler's follow-ups.
///
/// The handler borrows the current head. A success removes it and appends all
/// generated messages to the tail, in their returned order. Follow-ups can be
/// processed in the same invocation, within the caller's message budget.
/// Zero budget performs no work. The caller controls the size of each output
/// batch and all handler effects; failed handlers must leave retry safe.
///
/// # Errors
/// Stops on the first error, keeping the failed head and all pending
/// messages. Earlier successful work and its follow-ups remain committed.
///
/// # Panics
/// Propagates panics from the caller-provided handler or dropping messages.
pub fn message_cascade<M, E>(
    pending: &mut VecDeque<M>,
    budget: usize,
    mut handle: impl FnMut(&M) -> Result<Vec<M>, E>,
) -> Result<CascadeReport, CascadeFailure<E>> {
    let mut handled = 0;
    for count in 1..=budget {
        let Some(message) = pending.front() else {
            break;
        };
        let followups = handle(message).map_err(|error| CascadeFailure { handled, error })?;
        pending.pop_front();
        pending.extend(followups);
        handled = count;
    }
    Ok(CascadeReport {
        handled,
        pending: pending.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn followups_are_appended_after_pending_messages_and_in_returned_order() {
        let mut queue = VecDeque::from(["first", "second"]);
        let mut received = Vec::new();
        let result = message_cascade(&mut queue, 10, |message| {
            received.push(*message);
            Ok::<_, ()>(match *message {
                "first" => vec!["first child", "second child"],
                "second" => vec!["third child"],
                _ => vec![],
            })
        });

        assert_eq!(
            received,
            [
                "first",
                "second",
                "first child",
                "second child",
                "third child"
            ]
        );
        assert_eq!(
            result,
            Ok(CascadeReport {
                handled: 5,
                pending: 0
            })
        );
        assert!(queue.is_empty());
    }

    #[test]
    fn recurring_followups_stay_pending_when_the_budget_is_used() {
        let mut queue = VecDeque::from(["first", "second"]);
        let mut received = Vec::new();
        let report = message_cascade(&mut queue, 3, |message| {
            received.push(*message);
            Ok::<_, ()>(vec![*message])
        });

        assert_eq!(
            report,
            Ok(CascadeReport {
                handled: 3,
                pending: 2
            })
        );
        assert_eq!(received, ["first", "second", "first"]);
        assert_eq!(queue, VecDeque::from(["second", "first"]));
    }

    #[test]
    fn rejection_retains_failed_head_and_previous_followups_for_retry() {
        let mut queue = VecDeque::from(["first", "failing", "pending"]);
        let result = message_cascade(&mut queue, 10, |message| match *message {
            "first" => Ok(vec!["child"]),
            _ => Err("offline"),
        });

        assert_eq!(
            result,
            Err(CascadeFailure {
                handled: 1,
                error: "offline"
            })
        );
        assert_eq!(queue, VecDeque::from(["failing", "pending", "child"]));

        let mut received = Vec::new();
        let retry = message_cascade(&mut queue, 3, |message| {
            received.push(*message);
            Ok::<_, ()>(vec![])
        });
        assert_eq!(
            retry,
            Ok(CascadeReport {
                handled: 3,
                pending: 0
            })
        );
        assert_eq!(received, ["failing", "pending", "child"]);
    }

    #[test]
    fn empty_queue_and_zero_budget_invoke_no_handlers() {
        let mut queue = VecDeque::<&str>::new();
        let mut received = Vec::new();
        let result = message_cascade(&mut queue, 10, |message| {
            received.push(*message);
            Ok::<_, ()>(vec![])
        });
        assert_eq!(
            result,
            Ok(CascadeReport {
                handled: 0,
                pending: 0
            })
        );

        queue.push_back("pending");
        let result = message_cascade(&mut queue, 0, |message| {
            received.push(*message);
            Ok::<_, ()>(vec![])
        });
        assert_eq!(
            result,
            Ok(CascadeReport {
                handled: 0,
                pending: 1
            })
        );
        assert_eq!(queue, VecDeque::from(["pending"]));
        assert_eq!(received, Vec::<&str>::new());
    }
}
