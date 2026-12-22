//! Interval reservations per resource, with a waitlist on conflict.

use std::{collections::HashMap, fmt, hash::Hash, num::NonZeroU64};

use crate::reservation_book::{ReservationBook, ReservationError as BookReservationError};

/// Identifies one confirmed or waitlisted reservation request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReservationId(u64);

impl ReservationId {
    /// Returns the raw issue order behind this identifier.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Why a reservation request was rejected before it could queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleReservationError {
    /// The half-open range is empty or reversed.
    EmptyRange {
        /// Rejected range start tick, inclusive.
        start_tick: u64,
        /// Rejected range end tick, exclusive.
        end_tick: u64,
    },
}

impl fmt::Display for ScheduleReservationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRange {
                start_tick,
                end_tick,
            } => write!(
                formatter,
                "reservation range [{start_tick}, {end_tick}) is empty"
            ),
        }
    }
}

impl std::error::Error for ScheduleReservationError {}

/// Where an accepted reservation request landed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReservationOutcome {
    /// The range was free and is now booked.
    Confirmed {
        /// Identifier for later cancellation.
        id: ReservationId,
    },
    /// The range overlapped a booking and joined the resource waitlist.
    Waitlisted {
        /// Identifier for later cancellation.
        id: ReservationId,
        /// Zero-based position in that resource's waitlist at queue time.
        position: usize,
    },
}

/// What one cancellation did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelOutcome {
    /// No live reservation, confirmed or waitlisted, had that id.
    NotFound,
    /// A waitlisted entry was removed; nothing is promoted.
    CancelledWaitlisted,
    /// A booking was removed, possibly promoting a waitlisted entry.
    CancelledConfirmed {
        /// The first non-conflicting waitlisted entry promoted, if any.
        promoted: Option<ReservationId>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Confirmed,
    Waitlisted,
}

#[derive(Debug)]
struct Entry<R> {
    resource: R,
    start_tick: u64,
    end_tick: u64,
    status: Status,
}

#[derive(Debug)]
struct ResourceState {
    book: ReservationBook<ReservationId>,
    waitlist: Vec<ReservationId>,
}

/// Books half-open tick ranges on named resources, queueing conflicts.
///
/// Each resource admits one booking at a time through its own
/// [`ReservationBook`] at capacity one, so an overlapping request joins
/// that resource's waitlist instead of failing. Cancelling a booking
/// promotes the first waitlisted entry for that resource whose range no
/// longer conflicts with any remaining booking; entries ahead of it that
/// still conflict keep their place. Identifiers are issued in request
/// order and never reused.
#[derive(Debug)]
pub struct ReservationScheduler<R> {
    resources: HashMap<R, ResourceState>,
    entries: HashMap<ReservationId, Entry<R>>,
    next_id: u64,
}

impl<R: Eq + Hash + Clone> Default for ReservationScheduler<R> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: Eq + Hash + Clone> ReservationScheduler<R> {
    /// Creates an empty scheduler.
    #[must_use]
    pub fn new() -> Self {
        Self {
            resources: HashMap::new(),
            entries: HashMap::new(),
            next_id: 1,
        }
    }

    /// Books `[start_tick, end_tick)` on `resource`, or waitlists it.
    ///
    /// Ranges that merely touch, such as `[0, 5)` and `[5, 9)`, do not
    /// overlap and both confirm.
    ///
    /// # Errors
    /// Returns [`ScheduleReservationError`] when the range is empty or
    /// reversed; nothing is booked or queued then.
    pub fn reserve(
        &mut self,
        resource: R,
        start_tick: u64,
        end_tick: u64,
    ) -> Result<ReservationOutcome, ScheduleReservationError> {
        if start_tick >= end_tick {
            return Err(ScheduleReservationError::EmptyRange {
                start_tick,
                end_tick,
            });
        }
        let id = ReservationId(self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        let state = self
            .resources
            .entry(resource.clone())
            .or_insert_with(|| ResourceState {
                book: ReservationBook::new(NonZeroU64::MIN),
                waitlist: Vec::new(),
            });
        let booked = state
            .book
            .reserve(id, start_tick, end_tick, NonZeroU64::MIN);
        match booked {
            Ok(()) => {
                self.entries.insert(
                    id,
                    Entry {
                        resource,
                        start_tick,
                        end_tick,
                        status: Status::Confirmed,
                    },
                );
                Ok(ReservationOutcome::Confirmed { id })
            }
            Err((_, BookReservationError::InvalidInterval)) => {
                Err(ScheduleReservationError::EmptyRange {
                    start_tick,
                    end_tick,
                })
            }
            // A fresh derived id cannot duplicate, so both remaining
            // book rejections mean the range conflicts with a booking.
            Err((_, BookReservationError::Capacity | BookReservationError::Duplicate)) => {
                let position = state.waitlist.len();
                state.waitlist.push(id);
                self.entries.insert(
                    id,
                    Entry {
                        resource,
                        start_tick,
                        end_tick,
                        status: Status::Waitlisted,
                    },
                );
                Ok(ReservationOutcome::Waitlisted { id, position })
            }
        }
    }

    /// Cancels one reservation, promoting from the waitlist when a
    /// confirmed booking frees its resource.
    pub fn cancel(&mut self, id: ReservationId) -> CancelOutcome {
        let Some(entry) = self.entries.remove(&id) else {
            return CancelOutcome::NotFound;
        };
        let Some(state) = self.resources.get_mut(&entry.resource) else {
            return CancelOutcome::NotFound;
        };
        match entry.status {
            Status::Waitlisted => {
                state.waitlist.retain(|waitlisted| *waitlisted != id);
                CancelOutcome::CancelledWaitlisted
            }
            Status::Confirmed => {
                state.book.cancel(&id);
                let mut promoted = None;
                let mut index = 0_usize;
                while index < state.waitlist.len() {
                    let candidate = state.waitlist[index];
                    let Some(candidate_entry) = self.entries.get(&candidate) else {
                        index = index.saturating_add(1);
                        continue;
                    };
                    let (start_tick, end_tick) =
                        (candidate_entry.start_tick, candidate_entry.end_tick);
                    match state
                        .book
                        .reserve(candidate, start_tick, end_tick, NonZeroU64::MIN)
                    {
                        Ok(()) => {
                            state.waitlist.remove(index);
                            if let Some(candidate_entry) = self.entries.get_mut(&candidate) {
                                candidate_entry.status = Status::Confirmed;
                            }
                            promoted = Some(candidate);
                            break;
                        }
                        Err(_) => {
                            index = index.saturating_add(1);
                        }
                    }
                }
                CancelOutcome::CancelledConfirmed { promoted }
            }
        }
    }

    /// Returns confirmed bookings for `resource`, ordered by range
    /// start and then by identifier.
    #[must_use]
    pub fn reservations_for(&self, resource: &R) -> Vec<(ReservationId, u64, u64)> {
        let mut bookings: Vec<(ReservationId, u64, u64)> = self
            .entries
            .iter()
            .filter(|(_, entry)| entry.resource == *resource && entry.status == Status::Confirmed)
            .map(|(id, entry)| (*id, entry.start_tick, entry.end_tick))
            .collect();
        bookings.sort_by(|left, right| left.1.cmp(&right.1).then_with(|| left.0.cmp(&right.0)));
        bookings
    }

    /// Returns waitlisted identifiers for `resource` in queue order.
    #[must_use]
    pub fn waitlist_for(&self, resource: &R) -> Vec<ReservationId> {
        self.resources
            .get(resource)
            .map_or_default(|state| state.waitlist.clone())
    }

    /// Returns whether `[start_tick, end_tick)` overlaps no confirmed
    /// booking on `resource`. An empty range is never free.
    #[must_use]
    pub fn is_free(&self, resource: &R, start_tick: u64, end_tick: u64) -> bool {
        if start_tick >= end_tick {
            return false;
        }
        self.reservations_for(resource)
            .iter()
            .all(|(_, booked_start, booked_end)| {
                end_tick <= *booked_start || *booked_end <= start_tick
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn confirmed(outcome: ReservationOutcome) -> ReservationId {
        match outcome {
            ReservationOutcome::Confirmed { id } => id,
            ReservationOutcome::Waitlisted { id, .. } => {
                panic!("expected confirmation, got waitlist entry {id:?}")
            }
        }
    }

    #[test]
    fn first_reservation_confirms_and_overlapping_one_waitlists() {
        let mut scheduler = ReservationScheduler::new();
        let first = confirmed(scheduler.reserve("room", 0, 10).expect("range is valid"));
        assert_eq!(first.get(), 1);
        assert_eq!(
            scheduler.reserve("room", 5, 12).expect("range is valid"),
            ReservationOutcome::Waitlisted {
                id: ReservationId(2),
                position: 0
            }
        );
        assert_eq!(
            scheduler.reserve("room", 8, 20).expect("range is valid"),
            ReservationOutcome::Waitlisted {
                id: ReservationId(3),
                position: 1
            }
        );
        assert_eq!(
            scheduler.waitlist_for(&"room"),
            [ReservationId(2), ReservationId(3)]
        );
        assert_eq!(scheduler.reservations_for(&"room"), [(first, 0, 10)]);
    }

    #[test]
    fn adjacent_half_open_ranges_both_confirm() {
        let mut scheduler = ReservationScheduler::new();
        confirmed(scheduler.reserve("room", 0, 5).expect("range is valid"));
        confirmed(scheduler.reserve("room", 5, 9).expect("range is valid"));
        assert!(scheduler.is_free(&"room", 9, 10));
        assert!(!scheduler.is_free(&"room", 4, 5));
        assert!(!scheduler.is_free(&"room", 5, 5));
        assert_eq!(scheduler.waitlist_for(&"room"), [] as [ReservationId; 0]);
    }

    #[test]
    fn empty_or_reversed_range_is_rejected_without_queueing() {
        let mut scheduler = ReservationScheduler::new();
        assert_eq!(
            scheduler.reserve("room", 5, 5).expect_err("empty range"),
            ScheduleReservationError::EmptyRange {
                start_tick: 5,
                end_tick: 5
            }
        );
        assert_eq!(
            scheduler.reserve("room", 9, 3).expect_err("reversed range"),
            ScheduleReservationError::EmptyRange {
                start_tick: 9,
                end_tick: 3
            }
        );
        assert_eq!(
            scheduler.reservations_for(&"room"),
            [] as [(ReservationId, u64, u64); 0]
        );
        assert_eq!(scheduler.waitlist_for(&"room"), [] as [ReservationId; 0]);
    }

    #[test]
    fn cancelling_a_booking_promotes_the_first_waitlisted_entry() {
        let mut scheduler = ReservationScheduler::new();
        let booked = confirmed(scheduler.reserve("room", 0, 10).expect("range is valid"));
        scheduler.reserve("room", 2, 8).expect("range is valid");
        let second = scheduler.reserve("room", 4, 6).expect("range is valid");
        let ReservationOutcome::Waitlisted { id: second_id, .. } = second else {
            panic!("second request must waitlist");
        };
        assert_eq!(
            scheduler.cancel(booked),
            CancelOutcome::CancelledConfirmed {
                promoted: Some(ReservationId(2))
            }
        );
        assert_eq!(
            scheduler.reservations_for(&"room"),
            [(ReservationId(2), 2, 8)]
        );
        assert_eq!(scheduler.waitlist_for(&"room"), [second_id]);
    }

    #[test]
    fn promotion_skips_waitlisted_entries_that_still_conflict() {
        let mut scheduler = ReservationScheduler::new();
        let early = confirmed(scheduler.reserve("room", 0, 10).expect("range is valid"));
        confirmed(scheduler.reserve("room", 20, 30).expect("range is valid"));
        // Still conflicts with the 20-30 booking after the early one goes.
        scheduler.reserve("room", 15, 25).expect("range is valid");
        scheduler.reserve("room", 0, 5).expect("range is valid");
        assert_eq!(
            scheduler.cancel(early),
            CancelOutcome::CancelledConfirmed {
                promoted: Some(ReservationId(4))
            }
        );
        assert_eq!(
            scheduler.reservations_for(&"room"),
            [(ReservationId(4), 0, 5), (ReservationId(2), 20, 30)]
        );
        assert_eq!(scheduler.waitlist_for(&"room"), [ReservationId(3)]);
    }

    #[test]
    fn cancelling_waitlisted_or_unknown_entries_promotes_nothing() {
        let mut scheduler = ReservationScheduler::new();
        let booked = confirmed(scheduler.reserve("room", 0, 10).expect("range is valid"));
        scheduler.reserve("room", 0, 10).expect("range is valid");
        assert_eq!(
            scheduler.cancel(ReservationId(2)),
            CancelOutcome::CancelledWaitlisted
        );
        assert_eq!(scheduler.waitlist_for(&"room"), [] as [ReservationId; 0]);
        assert_eq!(scheduler.reservations_for(&"room"), [(booked, 0, 10)]);
        assert_eq!(scheduler.cancel(ReservationId(99)), CancelOutcome::NotFound);
        assert_eq!(
            scheduler.cancel(booked),
            CancelOutcome::CancelledConfirmed { promoted: None }
        );
    }

    #[test]
    fn resources_are_booked_and_waitlisted_independently() {
        let mut scheduler = ReservationScheduler::default();
        confirmed(scheduler.reserve("room", 0, 10).expect("range is valid"));
        confirmed(scheduler.reserve("lab", 0, 10).expect("range is valid"));
        scheduler.reserve("lab", 0, 10).expect("range is valid");
        assert_eq!(scheduler.reservations_for(&"room").len(), 1);
        assert_eq!(scheduler.waitlist_for(&"room"), [] as [ReservationId; 0]);
        assert_eq!(scheduler.waitlist_for(&"lab"), [ReservationId(3)]);
        assert!(scheduler.is_free(&"stage", 0, 10));
    }
}
