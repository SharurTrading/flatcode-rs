//! Store reusable indexed slots with nonrepeating per-slot generations.

/// Opaque identity within the issuing slot collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotHandle {
    index: usize,
    generation: u64,
}

struct Slot<T> {
    value: Option<T>,
    generation: u64,
}

/// Collection with per-slot identity generations.
pub struct GenerationalSlots<T> {
    slots: Vec<Slot<T>>,
    free: Vec<usize>,
}

impl<T> Default for GenerationalSlots<T> {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
        }
    }
}

impl<T> GenerationalSlots<T> {
    /// Insert a value and return a handle to its current generation.
    pub fn insert(&mut self, value: T) -> SlotHandle {
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index];
            slot.value = Some(value);
            SlotHandle {
                index,
                generation: slot.generation,
            }
        } else {
            let index = self.slots.len();
            self.slots.push(Slot {
                value: Some(value),
                generation: 0,
            });
            SlotHandle {
                index,
                generation: 0,
            }
        }
    }

    /// Borrow a live value if the handle's generation still matches.
    #[must_use]
    pub fn get(&self, handle: SlotHandle) -> Option<&T> {
        let slot = self.slots.get(handle.index)?;
        if slot.generation != handle.generation {
            return None;
        }
        slot.value.as_ref()
    }

    /// Mutably borrow a live value if the handle's generation still matches.
    pub fn get_mut(&mut self, handle: SlotHandle) -> Option<&mut T> {
        let slot = self.slots.get_mut(handle.index)?;
        if slot.generation != handle.generation {
            return None;
        }
        slot.value.as_mut()
    }

    /// Remove the matching live value and invalidate its handle.
    pub fn remove(&mut self, handle: SlotHandle) -> Option<T> {
        let slot = self.slots.get_mut(handle.index)?;
        if slot.generation != handle.generation {
            return None;
        }
        let value = slot.value.take()?;
        if let Some(next) = slot.generation.checked_add(1) {
            slot.generation = next;
            self.free.push(handle.index);
        }
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_handle_cannot_access_reused_slot() {
        let mut slots = GenerationalSlots::default();
        let first = slots.insert("first");
        assert_eq!(slots.remove(first), Some("first"));
        let second = slots.insert("second");
        assert_ne!(first, second);
        assert_eq!(slots.get(first), None);
        assert_eq!(slots.remove(first), None);
        assert_eq!(slots.get(second), Some(&"second"));
    }

    #[test]
    fn mutable_borrow_updates_authoritative_value() {
        let mut slots = GenerationalSlots::default();
        let handle = slots.insert(4);
        if let Some(value) = slots.get_mut(handle) {
            *value = 9;
        }
        assert_eq!(slots.remove(handle), Some(9));
    }

    #[test]
    fn retires_generation_exhausted_slot() {
        let mut slots = GenerationalSlots::default();
        let first = slots.insert(4);
        slots.slots[first.index].generation = u64::MAX;
        let terminal = SlotHandle {
            index: first.index,
            generation: u64::MAX,
        };
        assert_eq!(slots.remove(terminal), Some(4));
        let next = slots.insert(8);
        assert_ne!(first.index, next.index);
        assert_eq!(slots.get(terminal), None);
    }
}
