//! A LIFO stack with a fixed capacity that returns rejected items.

use std::fmt;

/// A bounded stack must have positive capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroCapacity;

impl fmt::Display for ZeroCapacity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("stack capacity must be positive")
    }
}

impl std::error::Error for ZeroCapacity {}

/// An item rejected because the stack was at capacity.
pub struct StackFull<T> {
    item: T,
}

impl<T> StackFull<T> {
    /// Recovers the rejected item.
    #[must_use]
    pub fn into_item(self) -> T {
        self.item
    }
}

impl<T> fmt::Debug for StackFull<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("StackFull").finish_non_exhaustive()
    }
}

impl<T> fmt::Display for StackFull<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("bounded stack is full")
    }
}

impl<T> std::error::Error for StackFull<T> {}

/// A last-in, first-out stack that never grows past its capacity.
///
/// Pushing onto a full stack fails without changing any stored item and
/// hands the rejected item back, so the caller can retry, divert or drop
/// it deliberately instead of losing it silently to truncation.
///
/// ```
/// use app_components::bounded_stack::BoundedStack;
/// let mut stack = BoundedStack::new(2)?;
/// stack.push("a")?;
/// stack.push("b")?;
/// assert_eq!(stack.peek(), Some(&"b"));
/// assert_eq!(stack.pop(), Some("b"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct BoundedStack<T> {
    capacity: usize,
    items: Vec<T>,
}

impl<T> BoundedStack<T> {
    /// Creates an empty stack with a positive item limit.
    ///
    /// # Errors
    /// Returns [`ZeroCapacity`] when `capacity` is zero.
    pub fn new(capacity: usize) -> Result<Self, ZeroCapacity> {
        if capacity == 0 {
            return Err(ZeroCapacity);
        }
        Ok(Self {
            capacity,
            items: Vec::new(),
        })
    }

    /// Pushes an item onto the top of the stack.
    ///
    /// # Errors
    /// Returns [`StackFull`] holding the item when the stack is already at
    /// capacity; the stored items are left unchanged.
    pub fn push(&mut self, item: T) -> Result<(), StackFull<T>> {
        if self.items.len() == self.capacity {
            return Err(StackFull { item });
        }
        self.items.push(item);
        Ok(())
    }

    /// Removes and returns the top item, if any.
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    /// Returns the top item without removing it.
    #[must_use]
    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    /// Returns the top item mutably without removing it.
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.items.last_mut()
    }

    /// Removes every item, keeping the capacity.
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Returns the number of stored items.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns whether the stack stores no items.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Returns the maximum number of stored items.
    #[must_use]
    pub const fn capacity(&self) -> usize {
        self.capacity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_capacity() {
        assert!(matches!(BoundedStack::<u32>::new(0), Err(ZeroCapacity)));
        assert!(ZeroCapacity.to_string().contains("positive"));
    }

    #[test]
    fn pops_in_last_in_first_out_order() {
        let mut stack = BoundedStack::new(3).expect("positive capacity");
        assert!(stack.is_empty());
        stack.push(1).expect("stack has room");
        stack.push(2).expect("stack has room");
        stack.push(3).expect("stack has room");
        assert_eq!(stack.len(), 3);
        assert_eq!(stack.pop(), Some(3));
        assert_eq!(stack.pop(), Some(2));
        assert_eq!(stack.pop(), Some(1));
        assert_eq!(stack.pop(), None);
        assert!(stack.is_empty());
    }

    #[test]
    fn full_stack_returns_the_item_and_keeps_its_contents() {
        let mut stack = BoundedStack::new(2).expect("positive capacity");
        stack.push(String::from("a")).expect("stack has room");
        stack.push(String::from("b")).expect("stack has room");
        let rejected = stack
            .push(String::from("c"))
            .expect_err("stack is at capacity");
        assert_eq!(rejected.into_item(), String::from("c"));
        assert_eq!(stack.len(), 2);
        assert_eq!(stack.peek().map(String::as_str), Some("b"));
    }

    #[test]
    fn peek_reads_the_top_without_removing_it() {
        let mut stack = BoundedStack::new(2).expect("positive capacity");
        assert_eq!(stack.peek(), None);
        stack.push(10).expect("stack has room");
        stack.push(20).expect("stack has room");
        assert_eq!(stack.peek(), Some(&20));
        assert_eq!(stack.len(), 2);
    }

    #[test]
    fn peek_mut_edits_the_top_in_place() {
        let mut stack: BoundedStack<i32> = BoundedStack::new(2).expect("positive capacity");
        assert_eq!(stack.peek_mut(), None);
        stack.push(1).expect("stack has room");
        stack.push(2).expect("stack has room");
        if let Some(top) = stack.peek_mut() {
            *top = (*top).saturating_add(40);
        }
        assert_eq!(stack.pop(), Some(42));
        assert_eq!(stack.pop(), Some(1));
    }

    #[test]
    fn clear_empties_the_stack_for_reuse() {
        let mut stack = BoundedStack::new(2).expect("positive capacity");
        stack.push(1).expect("stack has room");
        stack.push(2).expect("stack has room");
        stack.clear();
        assert!(stack.is_empty());
        assert_eq!(stack.capacity(), 2);
        assert_eq!(stack.pop(), None);
        stack.push(3).expect("cleared stack has room");
        assert_eq!(stack.peek(), Some(&3));
    }
}
