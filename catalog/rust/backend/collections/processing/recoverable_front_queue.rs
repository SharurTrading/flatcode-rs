//! Process exactly the front queue item, restoring its ownership and queue position on caller-reported failure.

use std::collections::VecDeque;

/// Process the front item while retaining it at the front after rejection.
///
/// # Errors
/// Returns the original operation error after restoring the returned item.
pub fn recoverable_front<T, R, E>(
    queue: &mut VecDeque<T>,
    operation: impl FnOnce(T) -> Result<R, (T, E)>,
) -> Result<Option<R>, E> {
    let Some(item) = queue.pop_front() else {
        return Ok(None);
    };
    match operation(item) {
        Ok(result) => Ok(Some(result)),
        Err((item, error)) => {
            queue.push_front(item);
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_owned_item_to_same_position_after_failure() {
        let mut queue = VecDeque::from([String::from("first"), String::from("second")]);
        assert_eq!(
            recoverable_front(&mut queue, |item| Err::<usize, _>((item, "retry"))),
            Err("retry")
        );
        assert_eq!(
            queue,
            VecDeque::from([String::from("first"), String::from("second")])
        );
        assert_eq!(
            recoverable_front(&mut queue, |item| Ok::<_, (String, ())>(item.len())),
            Ok(Some(5))
        );
        assert_eq!(queue, VecDeque::from([String::from("second")]));
    }

    #[test]
    fn distinguishes_empty_queue_from_operation_failure() {
        let mut queue = VecDeque::<u8>::new();
        assert_eq!(
            recoverable_front(&mut queue, |_| panic!("empty queue must not process")),
            Ok::<Option<()>, ()>(None)
        );
    }
}
