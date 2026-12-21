//! Maintain a fixed-capacity owned LIFO stack inside an array without heap allocation or unsafe initialization.

/// Fixed-size inline LIFO stack with only its occupied prefix populated.
pub struct InlineStack<T, const N: usize> {
    slots: [Option<T>; N],
    len: usize,
}

impl<T, const N: usize> Default for InlineStack<T, N> {
    fn default() -> Self {
        Self {
            slots: std::array::from_fn(|_| None),
            len: 0,
        }
    }
}

impl<T, const N: usize> InlineStack<T, N> {
    /// Push a value onto available capacity, returning ownership on rejection.
    ///
    /// # Errors
    /// Returns the original value if the stack is full.
    pub fn try_push(&mut self, value: T) -> Result<(), T> {
        let Some(slot) = self.slots.get_mut(self.len) else {
            return Err(value);
        };
        *slot = Some(value);
        self.len = self.len.saturating_add(1);
        Ok(())
    }

    /// Pop the last inserted remaining value.
    pub fn pop(&mut self) -> Option<T> {
        let index = self.len.checked_sub(1)?;
        let value = self.slots.get_mut(index)?.take()?;
        self.len = index;
        Some(value)
    }

    /// Borrow the most recently inserted remaining value.
    #[must_use]
    pub fn last(&self) -> Option<&T> {
        self.slots
            .get(self.len.checked_sub(1)?)
            .and_then(Option::as_ref)
    }

    /// Borrow values in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.slots[..self.len].iter().filter_map(Option::as_ref)
    }

    /// Return number of stored values.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Return whether the stack has no values.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_owned_values_and_lifo_order_at_fixed_capacity() {
        let mut stack = InlineStack::<String, 2>::default();
        assert_eq!(stack.try_push(String::from("a")), Ok(()));
        assert_eq!(stack.try_push(String::from("b")), Ok(()));
        assert_eq!(stack.try_push(String::from("c")), Err(String::from("c")));
        assert_eq!(
            stack.iter().map(String::as_str).collect::<Vec<_>>(),
            ["a", "b"]
        );
        assert_eq!(stack.last().map(String::as_str), Some("b"));
        assert_eq!(stack.pop().as_deref(), Some("b"));
        assert_eq!(stack.try_push(String::from("d")), Ok(()));
        assert_eq!(stack.pop().as_deref(), Some("d"));
    }

    #[test]
    fn zero_capacity_rejects_all_insertions() {
        let mut stack = InlineStack::<u8, 0>::default();
        assert_eq!(stack.try_push(7), Err(7));
        assert!(stack.is_empty());
        assert_eq!(stack.pop(), None);
    }
}
