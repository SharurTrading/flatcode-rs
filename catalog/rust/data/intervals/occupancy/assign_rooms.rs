//! Minimum meeting room allocation.

use crate::merge_ranges::InvalidRange;
use std::{
    cmp::Reverse,
    collections::{BTreeSet, BinaryHeap},
    ops::Range,
};
/// Assign overlapping bookings to the smallest available room number, opening a room only when required.
/// Half-open. Ties by input position. Return zero-based rooms in original order and None for empty bookings.
///
/// # Errors
/// Rejects any reversed booking.
pub fn assign_rooms(bookings: &[Range<u64>]) -> Result<Vec<Option<usize>>, InvalidRange> {
    let mut ordered: Vec<_> = bookings.iter().enumerate().collect();
    ordered.sort_by_key(|(_, r)| r.start);
    let mut rooms = vec![None; bookings.len()];
    let mut active = BinaryHeap::new();
    let mut free = BTreeSet::new();
    for (index, r) in ordered {
        if r.start > r.end {
            return Err(InvalidRange);
        }
        if r.is_empty() {
            continue;
        }
        while let Some(&Reverse((end, room))) = active.peek() {
            if end > r.start {
                break;
            }
            active.pop();
            free.insert(room);
        }
        let room = free.pop_first().unwrap_or(active.len());
        rooms[index] = Some(room);
        active.push(Reverse((r.end, room)));
    }
    Ok(rooms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_the_lowest_free_room_at_touching_endpoints() {
        let bookings = [5..7, 1..5, 1..4, 4..5, 1..1, 2..3];
        assert_eq!(
            assign_rooms(&bookings).unwrap(),
            [Some(0), Some(0), Some(1), Some(1), None, Some(2)]
        );
    }

    #[test]
    fn rejects_decreasing_endpoints() {
        let end = 1;
        assert_eq!(assign_rooms(&[0..0, 2..end]), Err(InvalidRange));
    }
}
