//! Lease the front owned queue item and return it to its original position on normal scope exit unless committed.

use std::collections::VecDeque;

/// Exclusive front-item lease, restoring the item if dropped without commit.
pub struct FrontItemLease<'a, T> {
    queue: &'a mut VecDeque<T>,
    item: Option<T>,
}

impl<'a, T> FrontItemLease<'a, T> {
    /// Lease the current front item, if the queue is nonempty.
    pub fn acquire(queue: &'a mut VecDeque<T>) -> Option<Self> {
        let item = queue.pop_front()?;
        Some(Self {
            queue,
            item: Some(item),
        })
    }

    /// Borrow the currently leased value.
    #[must_use]
    pub const fn get(&self) -> Option<&T> {
        self.item.as_ref()
    }

    /// Mutably borrow the currently leased value.
    pub fn get_mut(&mut self) -> Option<&mut T> {
        self.item.as_mut()
    }

    /// Consume the guard and transfer the leased value permanently out of the queue.
    #[must_use]
    pub fn commit(mut self) -> Option<T> {
        self.item.take()
    }
}

impl<T> Drop for FrontItemLease<'_, T> {
    fn drop(&mut self) {
        if let Some(item) = self.item.take() {
            // The queue remains exclusively borrowed and has space reserved by the initial removal.
            self.queue.push_front(item);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drop_restores_front_item_on_normal_early_error() {
        fn fail(queue: &mut VecDeque<String>) -> Result<(), &'static str> {
            let _lease = FrontItemLease::acquire(queue).ok_or("empty")?;
            Err("failed")
        }
        let mut queue = VecDeque::from([String::from("first"), String::from("second")]);
        assert_eq!(fail(&mut queue), Err("failed"));
        assert_eq!(
            queue,
            VecDeque::from([String::from("first"), String::from("second")])
        );
    }

    #[test]
    fn commit_transfers_item_without_requeue() {
        let mut queue = VecDeque::from([String::from("first"), String::from("second")]);
        let lease = FrontItemLease::acquire(&mut queue).expect("nonempty");
        assert_eq!(lease.commit().as_deref(), Some("first"));
        assert_eq!(queue, VecDeque::from([String::from("second")]));
    }

    #[test]
    fn requeues_mutated_value_and_distinguishes_empty_queue() {
        let mut queue = VecDeque::from([String::from("a")]);
        {
            let mut lease = FrontItemLease::acquire(&mut queue).expect("nonempty");
            lease.get_mut().expect("leased").push('b');
            assert_eq!(lease.get().map(String::as_str), Some("ab"));
        }
        assert_eq!(queue.pop_front().as_deref(), Some("ab"));
        assert!(FrontItemLease::acquire(&mut queue).is_none());
    }
}
